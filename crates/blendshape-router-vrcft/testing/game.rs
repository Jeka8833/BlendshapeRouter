//! A game that is not real: an OSCQuery server and an OSC receiver, for tests and for the examples. It
//! proves nothing about VRChat itself.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::Duration;
use vrchat_osc::hickory_proto::op::{Message, OpCode};
use vrchat_osc::hickory_proto::rr::rdata::{A, PTR, SRV};
use vrchat_osc::hickory_proto::rr::{Name, RData, Record};
use vrchat_osc::rosc::{self, OscPacket};

/// Address, letter of the type, access (1 reading, 2 writing), value.
pub type Node = (String, &'static str, u8, Value);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub type Received = Arc<Mutex<Vec<(String, Vec<rosc::OscType>)>>>;

/// An OSCQuery server and an OSC receiver.
pub struct FakeGame {
    pub osc: SocketAddr,
    pub http: SocketAddr,
    /// `/avatar/change` and all parameters: address, type, access, value.
    pub nodes: Arc<Mutex<Vec<Node>>>,
    /// Accepts questions but does not answer.
    pub silent: Arc<AtomicBool>,
    /// An avatar that is written is put on at once. Otherwise only its ID is shown, as VRChat does while
    /// the avatar is loading and also after a refusal.
    pub accepts: Arc<AtomicBool>,
    /// Does not notice messages, like a game that is busy.
    pub busy: Arc<AtomicBool>,
    /// Does not understand `%XX` in a question, like ChilloutVR.
    pub raw_paths: Arc<AtomicBool>,
    /// The program has ended.
    pub stopped: Arc<AtomicBool>,
    pub received: Received,
}

fn decode(path: &str) -> String {
    let (mut bytes, mut rest) = (Vec::new(), path.bytes());
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let hex = [rest.next().unwrap(), rest.next().unwrap()];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).unwrap(), 16).unwrap());
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).unwrap()
}

impl FakeGame {
    pub fn new() -> Self {
        let http = TcpListener::bind("127.0.0.1:0").unwrap();
        let osc = UdpSocket::bind("127.0.0.1:0").unwrap();
        osc.set_read_timeout(Some(Duration::from_millis(20))).unwrap();
        let game = Self {
            osc: osc.local_addr().unwrap(),
            http: http.local_addr().unwrap(),
            nodes: Arc::default(),
            silent: Arc::default(),
            accepts: Arc::default(),
            busy: Arc::default(),
            raw_paths: Arc::default(),
            stopped: Arc::default(),
            received: Arc::default(),
        };
        let (nodes, silent, stopped, port) =
            (game.nodes.clone(), game.silent.clone(), game.stopped.clone(), game.osc.port());
        let raw_paths = game.raw_paths.clone();
        std::thread::spawn(move || {
            for stream in http.incoming() {
                let mut stream = stream.unwrap();
                if stopped.load(SeqCst) {
                    continue;
                }
                let mut question = [0; 4096];
                let size = stream.read(&mut question).unwrap_or(0);
                let question = String::from_utf8_lossy(&question[..size]).into_owned();
                if silent.load(SeqCst) {
                    std::thread::spawn(move || {
                        sleep(Duration::from_secs(10));
                        drop(stream);
                    });
                    continue;
                }
                let path = question.split(' ').nth(1).unwrap_or("/").to_string();
                let answer = Self::answer(&lock(&nodes), &path, port, raw_paths.load(SeqCst));
                let (code, body) =
                    answer.map_or(("404 Not Found", String::new()), |v| ("200 OK", v.to_string()));
                // With the mark that C# puts at the beginning.
                let body = format!("\u{feff}{body}");
                let head = format!("HTTP/1.1 {code}\r\nContent-Length: {}\r\n\r\n", body.len());
                let _ = stream.write_all((head + &body).as_bytes());
            }
        });
        let (received, stopped) = (game.received.clone(), game.stopped.clone());
        let (nodes, accepts, busy) = (game.nodes.clone(), game.accepts.clone(), game.busy.clone());
        std::thread::spawn(move || {
            let mut buffer = [0; 65536];
            loop {
                let Ok(size) = osc.recv(&mut buffer) else { continue };
                if !stopped.load(SeqCst) && !busy.load(SeqCst) {
                    let (_, packet) = rosc::decoder::decode_udp(&buffer[..size]).unwrap();
                    Self::write(&packet, &mut lock(&nodes), accepts.load(SeqCst));
                    Self::take(packet, &received);
                }
            }
        });
        game
    }

    pub fn take(packet: OscPacket, received: &Received) {
        match packet {
            OscPacket::Message(message) => lock(received).push((message.addr, message.args)),
            OscPacket::Bundle(bundle) => {
                bundle.content.into_iter().for_each(|p| Self::take(p, received))
            }
        }
    }

    /// Values that are written can be read, also the ID of an avatar.
    fn write(packet: &OscPacket, nodes: &mut [Node], accepts: bool) {
        match packet {
            OscPacket::Bundle(bundle) => {
                bundle.content.iter().for_each(|p| Self::write(p, nodes, accepts));
            }
            OscPacket::Message(message) => {
                let json = |arg: &rosc::OscType| match arg {
                    rosc::OscType::Float(v) => json!(v),
                    rosc::OscType::Int(v) => json!(v),
                    rosc::OscType::Bool(v) => json!(v),
                    rosc::OscType::String(v) => json!(v),
                    _ => json!({}),
                };
                if let Some(node) = nodes.iter_mut().find(|n| n.0 == message.addr && n.2 & 2 != 0) {
                    node.3 = message.args.iter().map(json).collect();
                }
                if accepts
                    && message.addr == "/avatar/change"
                    && let Some(node) = nodes.iter_mut().find(|n| n.0 == "/avatar/name")
                {
                    node.3 = message.args.iter().map(json).collect();
                }
            }
        }
    }

    /// Tells the programs of this computer about the game until the process ends.
    pub fn announce(&self, name: &str) {
        let mut messages = Vec::new();
        for (kind, port) in [("_osc._udp", self.osc.port()), ("_oscjson._tcp", self.http.port())] {
            let service = Name::from_ascii(format!("{kind}.local.")).unwrap();
            let own = Name::from_ascii(format!("{name}.{kind}.local.")).unwrap();
            let mut message = Message::response(0, OpCode::Query);
            let data = [
                (service, RData::PTR(PTR(own.clone()))),
                (own.clone(), RData::SRV(SRV::new(0, 0, port, own.clone()))),
                (own, RData::A(A(Ipv4Addr::LOCALHOST))),
            ];
            for (owner, data) in data {
                message.add_answer(Record::from_rdata(owner, 120, data));
            }
            messages.push(message.to_vec().unwrap());
        }
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket2::SockRef::from(&socket).set_multicast_if_v4(&Ipv4Addr::LOCALHOST).unwrap();
        std::thread::spawn(move || {
            loop {
                for message in &messages {
                    let _ = socket.send_to(message, "224.0.0.251:5353");
                }
                sleep(Duration::from_millis(300));
            }
        });
    }

    fn answer(nodes: &[Node], path: &str, port: u16, raw: bool) -> Option<Value> {
        if path == "/?HOST_INFO" {
            return Some(json!({ "NAME": "any", "OSC_IP": "127.0.0.1", "OSC_PORT": port }));
        }
        let node = |(address, letter, access, value): &Node| json!({ "FULL_PATH": address, "TYPE": letter, "ACCESS": access, "VALUE": value });
        let path = if raw { path.into() } else { decode(path) };
        if let Some(found) = nodes.iter().find(|n| n.0 == path) {
            return Some(node(found));
        }
        // A folder has everything below it.
        let below = format!("{}/", path.trim_end_matches('/'));
        let all = nodes.iter().filter(|n| n.0.starts_with(&below));
        let all: serde_json::Map<_, _> = all.map(|n| (n.0.clone(), node(n))).collect();
        (!all.is_empty() || path == "/")
            .then(|| json!({ "FULL_PATH": path, "ACCESS": 0, "CONTENTS": all }))
    }

    /// Puts on an avatar with float parameters.
    pub fn wear(&self, id: &str, floats: &[&str]) {
        let mut nodes = vec![("/avatar/change".to_string(), "s", 3, json!([id]))];
        // ChilloutVR is not known to have it.
        if id.starts_with("avtr_") {
            nodes.push(("/avatar/name".to_string(), "s", 1, json!([id])));
        }
        nodes.extend(
            floats.iter().map(|n| (format!("/avatar/parameters/{n}"), "f", 3, json!([0.0]))),
        );
        *lock(&self.nodes) = nodes;
    }
    pub fn add(&self, name: &str, letter: &'static str, access: u8, value: Value) {
        lock(&self.nodes).push((format!("/avatar/parameters/{name}"), letter, access, value));
    }
    pub fn last(&self, name: &str) -> Option<rosc::OscType> {
        let address = format!("/avatar/parameters/{name}");
        lock(&self.received).iter().rev().find(|r| r.0 == address).map(|r| r.1[0].clone())
    }
    pub fn is(&self, name: &str, value: f32) -> bool {
        matches!(self.last(name), Some(rosc::OscType::Float(v)) if (v - value).abs() < 1e-4)
    }
    pub fn clear(&self) {
        lock(&self.received).clear();
    }
}
