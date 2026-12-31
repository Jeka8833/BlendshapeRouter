//! Sends OSC packets: the face and the messages of the application.
use super::Game;
use crate::avatar::{FACE, FACE_KEYS};
use crate::{OscType, OscValue, OscWrite};
use blendshape_router_core::internal::PacketMessage;
use blendshape_router_core::{Error, ErrorCode, OutputId, Packet, Protocol, Result};
use std::collections::HashMap;
use std::net::{SocketAddr, UdpSocket};
use std::sync::Arc;
use vrchat_osc::rosc;

/// Largest bundle.
const BUNDLE_SIZE: usize = 4096;
/// A bundle with the time tag "at once".
const BUNDLE: &[u8] = b"#bundle\0\0\0\0\0\0\0\0\x01";

/// A parameter of the avatar with the beginning of its message.
#[derive(Debug)]
struct Target {
    /// Address and type, filled up to 4 bytes. For a bool: false, then true.
    start: [Vec<u8>; 2],
    is_bool: bool,
}

/// Addresses of the current avatar.
#[derive(Debug, Default)]
pub(super) struct Addresses {
    /// The tag of the first one. Every avatar has own tags, so a packet for the old avatar can never
    /// go to addresses of the new one.
    first: u32,
    targets: Vec<Target>,
    /// The place of the native face, its keys have the tags behind all targets.
    face: Option<usize>,
    tags: HashMap<String, u32>,
}

fn osc_string(text: &str, buffer: &mut Vec<u8>) {
    buffer.extend(text.bytes());
    // At least one zero, then up to a multiple of 4.
    buffer.resize((buffer.len() + 4) & !3, 0);
}

impl Addresses {
    pub(super) fn new<'a>(
        first: u32,
        parameters: impl IntoIterator<Item = (&'a str, &'a [OscType])>,
    ) -> Self {
        let mut result = Self { first, ..Self::default() };
        for (address, types) in parameters {
            let is_bool = types.first() == Some(&OscType::Bool);
            let is_face = address == FACE && types == [OscType::Blob];
            let start = |letter: &str| {
                let mut start = Vec::new();
                osc_string(address, &mut start);
                osc_string(&format!(",{}", letter.repeat(types.len())), &mut start);
                start
            };
            let start = match (is_bool, is_face) {
                (true, _) => [start("F"), start("T")],
                (_, true) => [start("b"), Vec::new()],
                _ => [start("f"), Vec::new()],
            };
            if is_face {
                result.face = Some(result.targets.len());
            }
            result.tags.insert(address.into(), first + result.targets.len() as u32);
            result.targets.push(Target { start, is_bool });
        }
        result
    }
    /// The first tag for the next avatar.
    pub(super) fn end(&self) -> u32 {
        self.first_key() + if self.face.is_some() { FACE_KEYS } else { 0 }
    }
    fn first_key(&self) -> u32 {
        self.first + self.targets.len() as u32
    }
    /// The byte of the native face that this tag means.
    fn key(&self, tag: u32) -> Option<usize> {
        (self.first_key()..self.end()).contains(&tag).then(|| (tag - self.first_key()) as usize)
    }
    pub(super) fn tag(&self, address: &str) -> Option<u32> {
        self.tags.get(address).copied()
    }
    fn target(&self, tag: u32) -> Option<&Target> {
        self.targets.get(tag.checked_sub(self.first)? as usize)
    }
}

/// The protocol of one game.
pub(super) struct Sender {
    socket: UdpSocket,
    address: SocketAddr,
    game: Arc<Game>,
    addresses: Arc<Addresses>,
    bundle: Vec<u8>,
    /// Messages in the bundle.
    count: usize,
    /// The native face is always sent as a whole, so one lost packet does not matter.
    face: [u8; FACE_KEYS as usize],
    face_changed: bool,
}

pub(super) fn network_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::Network, error.to_string())
}

impl Sender {
    pub(super) fn new(address: SocketAddr, game: Arc<Game>) -> Result<Self> {
        let any: SocketAddr =
            if address.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { ([0_u16; 8], 0).into() };
        // Not connected: otherwise an answer "nobody listens" would be an error of the next packet.
        let socket = UdpSocket::bind(any).map_err(network_error)?;
        // Also to a broadcast address.
        socket.set_broadcast(true).map_err(network_error)?;
        Ok(Self {
            socket,
            address,
            game,
            addresses: Arc::default(),
            bundle: Vec::with_capacity(BUNDLE_SIZE),
            count: 0,
            face: [0; FACE_KEYS as usize],
            face_changed: false,
        })
    }

    fn flush(&mut self) -> Result<()> {
        let packet = match self.count {
            0 => return Ok(()),
            // One message goes without a bundle.
            1 => &self.bundle[BUNDLE.len() + 4..],
            _ => &self.bundle[..],
        };
        let sent = self.socket.send_to(packet, self.address);
        self.count = 0;
        self.bundle.clear();
        sent.map(|_| ()).map_err(network_error)
    }

    fn add(&mut self, message: &PacketMessage, values: &[(OutputId, f32)]) -> Result<()> {
        if !(self.addresses.first..self.addresses.end()).contains(&message.tag) {
            let new = self.game.addresses();
            if new.first != self.addresses.first {
                self.face.fill(0);
            }
            self.addresses = new;
        }
        let addresses = self.addresses.clone();
        if let Some(key) = addresses.key(message.tag) {
            self.face[key] = (values[message.start].1.clamp(0.0, 1.0) * 255.0).round() as u8;
            self.face_changed = true;
            return Ok(());
        }
        // A message for an avatar that is already gone.
        let Some(target) = addresses.target(message.tag) else { return Ok(()) };
        let values = &values[message.start..message.start + message.count];
        let on = target.is_bool && values.first().is_some_and(|v| v.1 > 0.5);
        let start = &target.start[usize::from(on)];
        self.begin(start, if target.is_bool { 0 } else { 4 * values.len() })?;
        if !target.is_bool {
            values.iter().for_each(|v| self.bundle.extend(v.1.to_be_bytes()));
        }
        Ok(())
    }

    /// The native face, if one of its keys was in the packet.
    fn add_face(&mut self) -> Result<()> {
        let addresses = self.addresses.clone();
        let changed = std::mem::take(&mut self.face_changed);
        let Some(target) = addresses.face.filter(|_| changed) else { return Ok(()) };
        // The number of bytes, the bytes and zeros up to a multiple of 4.
        self.begin(&addresses.targets[target].start[0], 4 + self.face.len().next_multiple_of(4))?;
        self.bundle.extend(FACE_KEYS.to_be_bytes());
        self.bundle.extend(self.face);
        self.bundle.resize(self.bundle.len().next_multiple_of(4), 0);
        Ok(())
    }

    /// Starts a message: its first part, `rest` more bytes follow.
    fn begin(&mut self, start: &[u8], rest: usize) -> Result<()> {
        let size = start.len() + rest;
        if self.count > 0 && self.bundle.len() + 4 + size > BUNDLE_SIZE {
            self.flush()?;
        }
        if self.count == 0 {
            self.bundle.extend(BUNDLE);
        }
        self.bundle.extend((size as u32).to_be_bytes());
        self.bundle.extend(start);
        self.count += 1;
        Ok(())
    }
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        self.bundle.clear();
        self.count = 0;
        for message in packet.internal_messages() {
            self.add(message, packet.values())?;
        }
        self.add_face()?;
        self.flush()
    }

    /// Every message of the application is sent once and in order: a repeat could press a button
    /// again.
    fn internal_work(&mut self) -> Result<()> {
        let mut result = Ok(());
        while let Some(message) = self.game.next_write() {
            if let Err(error) = self.socket.send_to(&message, self.address) {
                result = Err(network_error(error));
            }
        }
        result
    }
}

/// The bytes of a message of the application.
pub(super) fn encode(write: &OscWrite) -> Result<Vec<u8>> {
    let argument = |value: &OscValue| match value {
        OscValue::Bool(value) => rosc::OscType::Bool(*value),
        OscValue::Int32(value) => rosc::OscType::Int(*value),
        OscValue::Float32(value) => rosc::OscType::Float(*value),
        OscValue::Text(value) => rosc::OscType::String(value.clone()),
    };
    let args = write.values.iter().map(argument).collect();
    let message = rosc::OscMessage { addr: write.address.clone(), args };
    let packet = rosc::OscPacket::Message(message);
    let wrong = |text: String| {
        Error::new(ErrorCode::InvalidArgument, format!("`{}`: {text}", write.address))
    };
    if !write.address.starts_with('/') {
        return Err(wrong("an address starts with `/`".into()));
    }
    rosc::encoder::encode(&packet).map_err(|e| wrong(e.to_string()))
}

impl OscValue {
    /// Type of the value.
    pub(super) fn value_type(&self) -> OscType {
        match self {
            OscValue::Bool(_) => OscType::Bool,
            OscValue::Int32(_) => OscType::Int32,
            OscValue::Float32(_) => OscType::Float32,
            OscValue::Text(_) => OscType::Text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OscType::{Bool, Float32};

    fn game(parameters: &[(&str, &[OscType])], first: u32) -> (Sender, UdpSocket, Arc<Game>) {
        let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver.set_read_timeout(Some(std::time::Duration::from_secs(1))).unwrap();
        let game = Arc::new(Game::default());
        game.set_addresses(Addresses::new(first, parameters.iter().copied()));
        let sender = Sender::new(receiver.local_addr().unwrap(), game.clone()).unwrap();
        (sender, receiver, game)
    }
    fn receive(socket: &UdpSocket) -> rosc::OscPacket {
        let mut buffer = [0; 65536];
        let size = socket.recv(&mut buffer).unwrap();
        assert!(size <= BUNDLE_SIZE && size.is_multiple_of(4));
        let (rest, packet) = rosc::decoder::decode_udp(&buffer[..size]).unwrap();
        assert!(rest.is_empty());
        packet
    }
    fn message(packet: &rosc::OscPacket) -> (String, Vec<rosc::OscType>) {
        let rosc::OscPacket::Message(message) = packet else { panic!("{packet:?}") };
        (message.addr.clone(), message.args.clone())
    }

    /// Our own encoder against `rosc`, with names that are not simple.
    #[test]
    fn packets_are_right() {
        let four = [Float32; 4];
        let names: [(&str, &[OscType]); 4] = [
            ("/avatar/parameters/a b", &[Float32]),
            ("/avatar/parameters/Лицо/v2/JawOpen", &[Bool]),
            ("/avatar/parameters/x", &[Bool]),
            ("/tracking/eye/LeftRightPitchYaw", &four),
        ];
        let (mut sender, receiver, _) = game(&names, 100);
        let values: Vec<_> =
            [0.25, 1.0, 0.0, 1.0, -2.0, 3.0, 45.5].map(|v| (OutputId::new(1), v)).into();
        let at = |tag: u32, start, count| PacketMessage { tag: 100 + tag, start, count };
        // An own tag that is not known belongs to an old avatar and is left out.
        let all = [
            at(0, 0, 1),
            at(1, 1, 1),
            at(2, 2, 1),
            at(3, 3, 4),
            PacketMessage { tag: 5, start: 0, count: 1 },
        ];
        for message in &all {
            sender.add(message, &values).unwrap();
        }
        sender.flush().unwrap();
        let rosc::OscPacket::Bundle(bundle) = receive(&receiver) else { panic!() };
        assert_eq!((bundle.timetag.seconds, bundle.timetag.fractional), (0, 1));
        let float = rosc::OscType::Float;
        let expected = [
            (names[0].0, vec![float(0.25)]),
            (names[1].0, vec![rosc::OscType::Bool(true)]),
            (names[2].0, vec![rosc::OscType::Bool(false)]),
            (names[3].0, vec![float(1.0), float(-2.0), float(3.0), float(45.5)]),
        ];
        let got: Vec<_> = bundle.content.iter().map(message).collect();
        assert_eq!(got, expected.map(|(name, args)| (name.to_string(), args)));

        sender.add(&all[0], &values).unwrap();
        sender.flush().unwrap();
        assert_eq!(message(&receive(&receiver)).0, names[0].0);
    }

    /// Against `rosc`: always all 102 bytes, and nothing of the old avatar stays.
    #[test]
    fn the_native_face_is_one_message() {
        let names: [(&str, &[OscType]); 2] =
            [("/avatar/parameters/v2/JawOpen", &[Float32]), (FACE, &[OscType::Blob])];
        let (mut sender, receiver, game) = game(&names, 10);
        assert_eq!(game.addresses().end(), 10 + 2 + 102);
        let mut send = |list: &[(u32, f32)]| {
            for (tag, value) in list {
                let values = [(OutputId::new(1), *value)];
                sender.add(&PacketMessage { tag: *tag, start: 0, count: 1 }, &values).unwrap();
            }
            sender.add_face().unwrap();
            sender.flush().unwrap();
        };
        let face = |list: &[(usize, u8)]| {
            let mut face = vec![0; 102];
            list.iter().for_each(|(key, value)| face[*key] = *value);
            (FACE.to_string(), vec![rosc::OscType::Blob(face)])
        };
        // Together with a usual parameter.
        send(&[(10, 0.5), (12 + 36, 1.0), (12, 0.5)]);
        let rosc::OscPacket::Bundle(bundle) = receive(&receiver) else { panic!() };
        assert_eq!(bundle.content.len(), 2);
        assert_eq!(message(&bundle.content[1]), face(&[(36, 255), (0, 128)]));
        // The other keys keep their values.
        send(&[(12 + 101, 2.0)]);
        assert_eq!(message(&receive(&receiver)), face(&[(36, 255), (0, 128), (101, 255)]));
        game.set_addresses(Addresses::new(game.addresses().end(), names));
        send(&[(114 + 2 + 5, 0.2)]);
        assert_eq!(message(&receive(&receiver)), face(&[(5, 51)]));
        // Without a change of the face there is no message.
        send(&[(114, 0.25)]);
        assert_eq!(message(&receive(&receiver)).0, names[0].0);
    }

    #[test]
    fn many_messages_become_several_bundles() {
        let names: Vec<_> = (0..300).map(|k| format!("/avatar/parameters/name{k}")).collect();
        let parameters: Vec<_> = names.iter().map(|n| (n.as_str(), &[Float32][..])).collect();
        let (mut sender, receiver, _) = game(&parameters, 0);
        let values = [(OutputId::new(1), 0.5)];
        for tag in 0..300 {
            sender.add(&PacketMessage { tag, start: 0, count: 1 }, &values).unwrap();
        }
        sender.flush().unwrap();
        let mut count = 0;
        while count < 300 {
            let rosc::OscPacket::Bundle(bundle) = receive(&receiver) else { panic!() };
            count += bundle.content.len();
        }
        assert_eq!(count, 300);
    }

    #[test]
    fn own_messages_keep_their_order() {
        let (mut sender, receiver, game) = game(&[], 0);
        let write = |value| OscWrite { address: "/avatar/change".into(), values: vec![value] };
        let values = [
            OscValue::Text("avtr_я".into()),
            OscValue::Int32(-5),
            OscValue::Bool(true),
            OscValue::Float32(0.5),
        ];
        let messages = values.map(|v| encode(&write(v)).unwrap());
        game.write(messages.to_vec(), None).unwrap();
        sender.internal_work().unwrap();
        let got: Vec<_> = (0..4).map(|_| message(&receive(&receiver)).1.remove(0)).collect();
        use rosc::OscType::*;
        assert_eq!(got, [String("avtr_я".into()), Int(-5), Bool(true), Float(0.5)]);
        // A part of the messages never gets into the queue.
        assert_eq!(game.write(vec![vec![0]; 2000], None).unwrap_err().code(), ErrorCode::QueueFull);
        assert!(game.next_write().is_none());
        let wrong = OscWrite { address: "avatar".into(), values: Vec::new() };
        assert_eq!(encode(&wrong).unwrap_err().code(), ErrorCode::InvalidArgument);
    }
}
