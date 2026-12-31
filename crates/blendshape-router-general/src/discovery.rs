//! Waits for receivers that tell about themselves over UDP. Every protocol has one thread for it, and one
//! place for the addresses that it knows.
use blendshape_router_core::internal::{Handle, Job, is_this_computer};
use blendshape_router_core::{
    ConnectionId, ConnectionInfo, ConnectionRequest, Decision, Error, ErrorCode, EventKind,
    ProtocolId, Result, Router,
};
use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// How often the thread looks at everything except packets.
const STEP: Duration = Duration::from_millis(100);
/// After this silence a receiver that was refused or closed is a new one.
const FORGET: Duration = Duration::from_secs(10);
/// The thread closes the last socket some time after a stop. So long a port that was ours can still be busy.
const CLOSING: Duration = Duration::from_millis(20);
/// A broken or evil program must not fill the memory.
const MAXIMUM_KNOWN: usize = 256;
/// The same for one receiver, by its IP. One packet can have hundreds of ports: without this limit it would take
/// all places, or open a connection to every port.
const MAXIMUM_ADDRESSES: usize = 30;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A receiver that waits for a face.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    pub(crate) address: SocketAddr,
    pub(crate) name: String,
    /// Only iFacialMocap: numbers in the way of Facemotion3D.
    pub(crate) facemotion3d: bool,
}

/// The differences between the protocols.
pub(crate) struct Kind {
    pub(crate) protocol: ProtocolId,
    pub(crate) port: u16,
    /// Several programs of this computer can wait on the port at the same time. That works only for
    /// broadcasts: a packet for one address is given to the first program.
    pub(crate) shared: bool,
    /// For how long a connected receiver can be silent after the end of the connection.
    pub(crate) silence: Duration,
    /// Reads a packet from this IP. Not all of them are for us.
    pub(crate) read: fn(&[u8], IpAddr) -> Vec<Found>,
    pub(crate) open: Open,
}

/// Opens a connection. The switch is `Found::facemotion3d`.
type Open = Box<dyn Fn(&Handle, &Found, Arc<AtomicBool>) -> Result<ConnectionId> + Send + Sync>;

enum State {
    /// The filter of the application thinks since this moment.
    Asked(Instant, ConnectionRequest),
    Open(ConnectionId, Arc<AtomicBool>),
    /// Refused, or closed by the application, whoever has opened it. The last time when the receiver was heard.
    Closed(Instant),
}

/// The address of a receiver, the same for every address of this computer: a broadcast comes from the one in
/// the network, although the program is known as `127.0.0.1`. The local one also survives a change of the
/// network.
fn receiver(address: SocketAddr) -> SocketAddr {
    let local = if address.is_ipv4() {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    } else {
        IpAddr::V6(Ipv6Addr::LOCALHOST)
    };
    let ip = if is_this_computer(address.ip()) { local } else { address.ip() };
    SocketAddr::new(ip, address.port())
}

/// There is no place for one more address of this receiver.
fn is_full(known: &HashMap<SocketAddr, State>, receiver: IpAddr) -> bool {
    let same = known.keys().filter(|address| address.ip() == receiver).count();
    known.len() >= MAXIMUM_KNOWN || same >= MAXIMUM_ADDRESSES
}

/// One discovery with its settings.
struct Active {
    handle: Handle,
    kind: Kind,
    socket: Arc<UdpSocket>,
    known: Mutex<HashMap<SocketAddr, State>>,
    stopped: AtomicBool,
}

#[derive(Default)]
struct Slot {
    active: Option<Arc<Active>>,
    /// The last socket. After a stop the thread can still hold it for a moment.
    socket: Weak<UdpSocket>,
    /// Its port.
    port: Option<u16>,
    closed: bool,
}

/// The discovery of one protocol of one router.
#[derive(Default)]
struct Discovery {
    slot: Mutex<Slot>,
    signal: Condvar,
}

/// Starts to wait, or replaces the settings.
pub(crate) fn start(router: &Router, kind: Kind) -> Result<()> {
    let handle = router.internal_handle();
    let protocol = kind.protocol;
    let discovery = handle.global(protocol, "BlendshapeRouter discovery", || {
        let discovery = Arc::<Discovery>::default();
        let (run, end) = (discovery.clone(), discovery.clone());
        let body: Job = Box::new(move || run.run());
        Ok((discovery, body, Box::new(move || end.close())))
    })?;
    let mut slot = lock(&discovery.slot);
    let old = slot.socket.upgrade();
    let same = old.filter(|s| s.local_addr().is_ok_and(|a| a.port() == kind.port));
    let socket = match same {
        Some(socket) => socket,
        None => {
            let limit = if slot.port == Some(kind.port) { CLOSING } else { Duration::ZERO };
            Arc::new(open_port(kind.port, kind.shared, limit)?)
        }
    };
    (slot.socket, slot.port) = (Arc::downgrade(&socket), Some(kind.port));
    let (known, stopped) = (Mutex::default(), AtomicBool::new(false));
    let active = Arc::new(Active { handle: handle.clone(), kind, socket, known, stopped });
    if let Some(old) = slot.active.replace(active.clone()) {
        old.stopped.store(true, Relaxed);
    }
    let stop = Arc::downgrade(&discovery);
    handle.set_discovery(protocol, move || {
        active.stopped.store(true, Relaxed);
        if let Some(discovery) = stop.upgrade() {
            // Not a newer one.
            lock(&discovery.slot).active.take_if(|a| Arc::ptr_eq(a, &active));
        }
    })?;
    // Only now: with two calls at the same time the stop must belong to the search that stays.
    drop(slot);
    discovery.signal.notify_all();
    Ok(())
}

/// `limit`: for how long a busy port is tried again.
fn open_port(port: u16, shared: bool, limit: Duration) -> Result<UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let open = || {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        if shared {
            socket.set_reuse_address(true)?;
            // Not every system has it.
            #[cfg(unix)]
            let _ = socket.set_reuse_port(true);
        }
        socket.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into())?;
        socket.set_read_timeout(Some(STEP))?;
        std::io::Result::Ok(socket.into())
    };
    let is_busy = |error: &std::io::Error| {
        [ErrorKind::AddrInUse, ErrorKind::PermissionDenied].contains(&error.kind())
    };
    let (start, mut result) = (Instant::now(), open());
    while result.as_ref().is_err_and(is_busy) && start.elapsed() < limit {
        sleep(Duration::from_millis(1));
        result = open();
    }
    result.map_err(|error| {
        let text = format!("cannot wait for receivers on the UDP port {port}: {error}");
        let hint = if is_busy(&error) {
            ". Another program uses it, maybe the receiver itself"
        } else {
            ""
        };
        Error::new(ErrorCode::Network, text + hint)
    })
}

impl Discovery {
    fn close(&self) {
        let mut slot = lock(&self.slot);
        (slot.closed, slot.active) = (true, None);
        self.signal.notify_all();
    }

    fn run(&self) {
        loop {
            let active = {
                let mut slot = lock(&self.slot);
                loop {
                    if slot.closed {
                        return;
                    }
                    match &slot.active {
                        Some(active) => break active.clone(),
                        None => {
                            slot = self.signal.wait(slot).unwrap_or_else(PoisonError::into_inner)
                        }
                    }
                }
            };
            let packet = active.receive();
            // The settings can be replaced meanwhile, the packet is for the new ones.
            let newest = lock(&self.slot).active.clone();
            let Some(active) = newest.filter(|a| Arc::ptr_eq(&a.socket, &active.socket)) else {
                continue;
            };
            packet.into_iter().for_each(|found| active.heard(found));
            active.look_after();
        }
    }
}

impl Active {
    /// Waits for one packet, but not for long.
    fn receive(&self) -> Vec<Found> {
        let mut packet = [0; 4096];
        match self.socket.recv_from(&mut packet) {
            Ok((size, from)) => return (self.kind.read)(&packet[..size], from.ip()),
            Err(e) if [ErrorKind::WouldBlock, ErrorKind::TimedOut].contains(&e.kind()) => {}
            // For example a packet that is too long. It must not become an endless fast loop.
            Err(_) => sleep(STEP),
        }
        Vec::new()
    }

    /// Late answers, connections that the application has closed, receivers that are silent.
    fn look_after(&self) {
        let Ok(open) = self.handle.connections() else { return };
        let mut known = lock(&self.known);
        // Also what the application has connected by its address: after its end it must stay closed like the others.
        // The receiver itself may be silent as long as it gets a face.
        for connection in open.iter().filter(|c| c.protocol == self.kind.protocol) {
            let is_same = |s: &State| matches!(s, State::Open(id, _) if *id == connection.id);
            if !known.values().any(is_same) {
                let state = known.entry(receiver(connection.address));
                let state = state.or_insert(State::Closed(Instant::now()));
                if matches!(state, State::Closed(_)) {
                    // Only iFacialMocap has a switch.
                    let facemotion3d = self.handle.extension(connection.id).unwrap_or_default();
                    *state = State::Open(connection.id, facemotion3d);
                }
            }
        }
        let forget = FORGET + self.kind.silence;
        known.retain(|_, state| match state {
            State::Asked(since, request) if since.elapsed() >= Handle::CALLBACK_TIME => {
                self.handle.is_allowed(request, Err(Handle::no_answer()));
                *state = State::Closed(Instant::now());
                true
            }
            State::Open(id, _) if !open.iter().any(|c| c.id == *id) => {
                *state = State::Closed(Instant::now());
                true
            }
            State::Closed(heard) => heard.elapsed() < forget,
            _ => true,
        });
    }

    fn heard(self: &Arc<Self>, found: Found) {
        let found = Found { address: receiver(found.address), ..found };
        let Ok(open) = self.handle.connections() else { return };
        let mut known = lock(&self.known);
        match known.get_mut(&found.address) {
            Some(State::Asked(..)) => return,
            Some(State::Open(id, facemotion3d)) if open.iter().any(|c| c.id == *id) => {
                return facemotion3d.store(found.facemotion3d, Relaxed);
            }
            // The application has closed it: it stays closed while the receiver is heard.
            Some(state) => return *state = State::Closed(Instant::now()),
            None => {}
        }
        let is_same = |c: &ConnectionInfo| {
            c.protocol == self.kind.protocol && receiver(c.address) == found.address
        };
        // The application has already connected to it by its address.
        if is_full(&known, found.address.ip()) || open.iter().any(is_same) {
            return;
        }
        let here = found.address.ip().is_loopback();
        let name = found.name.clone();
        let request = self.handle.request(self.kind.protocol, name, found.address, here);
        known.insert(found.address, State::Asked(Instant::now(), request.clone()));
        drop(known);
        let active = self.clone();
        self.handle.ask(request, move |decision| active.answer(&found, decision));
    }

    /// The filter has decided.
    fn answer(&self, found: &Found, decision: Result<Decision>) {
        let mut known = lock(&self.known);
        // After 2 s the answer is late. After a stop nobody waits for it.
        let Some(state) = known.get_mut(&found.address) else { return };
        let State::Asked(_, request) = &*state else { return };
        if self.stopped.load(Relaxed) {
            return;
        }
        let request = request.clone();
        *state = State::Closed(Instant::now());
        if self.handle.is_allowed(&request, decision) {
            let facemotion3d = Arc::new(AtomicBool::new(found.facemotion3d));
            match (self.kind.open)(&self.handle, found, facemotion3d.clone()) {
                Ok(id) => *state = State::Open(id, facemotion3d),
                Err(error) => self.handle.report(&request, EventKind::Failed, Some(&error)),
            }
        }
    }
}

// ---- What the receivers send.

/// iFacialMocap: a fixed text for the phone. The data goes to a fixed port, not to the port of the sender.
pub(crate) fn ifacialmocap(packet: &[u8], from: IpAddr) -> Vec<Found> {
    let start = b"iFacialMocap_sahuasouryya9218sauhuiayeta91555dy3719";
    if !packet.starts_with(start) {
        return Vec::new();
    }
    let v2 = b"sendDataVersion=v2";
    let facemotion3d = packet.windows(v2.len()).any(|part| part == v2);
    let name = if facemotion3d { "Facemotion3D" } else { "iFacialMocap" }.into();
    let address = (from, crate::ifacialmocap::RECEIVER_PORT).into();
    vec![Found { address, name, facemotion3d }]
}

/// A number from 1 to 65535, also as a text.
fn port(value: &serde_json::Value) -> Option<u16> {
    let number = value.as_u64().or_else(|| value.as_str()?.trim().parse().ok())?;
    u16::try_from(number).ok().filter(|port| *port > 0)
}

fn json(packet: &[u8], from: IpAddr, keys: &[&str], name: &str) -> Vec<Found> {
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(packet) else { return Vec::new() };
    let name = value["sentBy"].as_str().filter(|n| !n.is_empty()).unwrap_or(name);
    let ports = keys.iter().find_map(|key| {
        let value = &value[key];
        let list = value.as_array().map_or(std::slice::from_ref(value), Vec::as_slice);
        let ports: Vec<_> = list.iter().filter_map(port).collect();
        (!ports.is_empty()).then_some(ports)
    });
    let found =
        |port| Found { address: (from, port).into(), name: name.into(), facemotion3d: false };
    ports.into_iter().flatten().map(found).collect()
}

/// MeowFace: `{"port":12345}`, or a list in `ports`.
pub(crate) fn meowface(packet: &[u8], from: IpAddr) -> Vec<Found> {
    json(packet, from, &["port", "ports"], "MeowFace")
}

/// FoxyFace: `{"Port":25747,"InterfaceVersion":"1.0"}`.
pub(crate) fn foxyface(packet: &[u8], from: IpAddr) -> Vec<Found> {
    json(packet, from, &["Port"], "FoxyFace")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(router: &Router, port: u16) -> Result<()> {
        let open: Open = Box::new(|_, _, _| Err(Error::new(ErrorCode::Internal, "not here")));
        let (protocol, silence) = (ProtocolId::FOXYFACE, Duration::ZERO);
        start(router, Kind { protocol, port, shared: false, silence, read: foxyface, open })
    }

    /// The thread lets the old socket go some time after the stop, and closing it takes a moment too.
    #[test]
    fn a_search_can_start_while_the_old_socket_is_closing() {
        let (router, port) = (Router::new(), crate::tests::free_port());
        for _ in 0..20 {
            search(&router, port).unwrap();
            let make = || unreachable!("it was made by the first search");
            let handle = router.internal_handle();
            let made = handle.global::<Arc<Discovery>>(ProtocolId::FOXYFACE, "", make).unwrap();
            // The slot, the function that stops it, and the thread.
            while lock(&made.slot).active.as_ref().map_or(0, Arc::strong_count) < 3 {
                std::thread::yield_now();
            }
            router.stop_discovery(ProtocolId::FOXYFACE).unwrap();
            let old = lock(&made.slot).socket.clone();
            while old.strong_count() > 0 {
                std::hint::spin_loop();
            }
            search(&router, port).unwrap();
            router.stop_discovery(ProtocolId::FOXYFACE).unwrap();
        }
    }

    /// Whichever of two searches stays, the stop is for that one.
    #[test]
    fn a_search_from_two_threads_can_be_stopped() {
        let (router, port) = (Router::new(), crate::tests::free_port());
        let together = std::sync::Barrier::new(4);
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(1) {
            std::thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(|| (together.wait(), search(&router, port).unwrap()));
                }
            });
            router.stop_discovery(ProtocolId::FOXYFACE).unwrap();
            let make = || unreachable!("it was made by the first search");
            let made =
                router.internal_handle().global::<Arc<Discovery>>(ProtocolId::FOXYFACE, "", make);
            assert!(lock(&made.unwrap().slot).active.is_none(), "it still searches");
        }
    }

    #[test]
    fn one_receiver_does_not_take_all_places() {
        let mut known = HashMap::new();
        let mut add = |ip: [u8; 4], ports: std::ops::Range<u16>| {
            for port in ports {
                known.insert((ip, port).into(), State::Closed(Instant::now()));
            }
            [[10, 0, 0, 1], [10, 0, 0, 2]].map(|ip| is_full(&known, ip.into()))
        };
        assert_eq!(add([10, 0, 0, 1], 1..30), [false, false]);
        assert_eq!(add([10, 0, 0, 1], 30..31), [true, false]);
        // Many receivers together.
        for k in 3..10 {
            add([10, 0, 0, k], 1..31);
        }
        assert_eq!(add([10, 0, 0, 10], 1..16), [true, false]);
        assert_eq!(add([10, 0, 0, 10], 16..17), [true, true]);
    }
}
