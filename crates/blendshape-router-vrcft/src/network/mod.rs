//! VRChat and ChilloutVR with network: discovery, avatars, the face and any other address.
//!
//! One thread with a small `tokio` runtime does everything that waits for the network. The packets of
//! the face are sent by the thread of the connection.
mod osc;
mod oscquery;
#[cfg(test)]
mod tests;
mod watch;

use crate::{OscType, OscValue, VrchatOutput};
use blendshape_router_core::internal::Handle;
use blendshape_router_core::{
    ConnectionConfig, ConnectionId, Delivery, Error, ErrorCode, ProtocolId, Result, Router, Setup,
};
use osc::{Addresses, Sender};
use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use watch::Network;

/// The write queue of a connection holds so many messages.
const MAXIMUM_WRITES: usize = 1024;
/// The game shows the ID of a refused avatar until the message with the next one arrives.
const REPLACED_TIME: Duration = Duration::from_secs(5);

/// Settings of VRChat connections.
#[derive(Clone, Debug, PartialEq)]
pub struct VrchatOptions {
    config: ConnectionConfig,
    avatar_poll: Duration,
    refresh: Duration,
}

impl Default for VrchatOptions {
    fn default() -> Self {
        Self {
            config: ConnectionConfig::default(),
            avatar_poll: Duration::from_millis(500),
            refresh: Duration::from_secs(1),
        }
    }
}

impl VrchatOptions {
    /// The default settings.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(mut self, config: ConnectionConfig) -> Self {
        self.config = config;
        self
    }
    /// Sets how often the avatar is checked. Default: 0.5 s.
    pub fn with_avatar_poll(mut self, period: Duration) -> Self {
        self.avatar_poll = period;
        self
    }
    /// Sets how often every value is sent again. Default: 1 s.
    pub fn with_refresh(mut self, period: Duration) -> Self {
        self.refresh = period;
        self
    }
}

/// An address that the game reports through OSCQuery.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OscNode {
    /// The full address.
    pub address: String,
    /// Types of the values.
    pub types: Vec<OscType>,
    /// The value can be read.
    pub readable: bool,
    /// The value can be written.
    pub writable: bool,
    /// The last known values. Empty: unknown.
    pub values: Vec<OscValue>,
}

impl OscNode {
    fn is_on(&self) -> bool {
        self.values == [OscValue::Bool(true)]
    }
}

/// One message to write.
#[derive(Clone, Debug, PartialEq)]
pub struct OscWrite {
    /// The full address.
    pub address: String,
    /// The values, usually one.
    pub values: Vec<OscValue>,
}

/// Result of a read. New results can appear.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum OscReadResult {
    /// The fresh values.
    Values(Vec<OscValue>),
    /// The game does not have this address.
    NoAddress,
    /// The address exists, but the game did not give a value.
    NoValue,
    /// No answer in time.
    NoConnection,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the parts of a connection share: this module, the worker and the task that watches the avatar.
#[derive(Debug, Default)]
struct Game {
    /// Where the game answers questions. `None`: only OSC.
    oscquery: Option<SocketAddr>,
    /// Addresses of the avatar for the face.
    addresses: Mutex<Arc<Addresses>>,
    /// Everything that the game has shown.
    nodes: Mutex<Vec<OscNode>>,
    writes: Mutex<VecDeque<Vec<u8>>>,
    /// The avatars that the application has asked for, and when. The last one counts, and for `REPLACED_TIME`
    /// also the ones before it.
    wanted: Mutex<Vec<(String, Instant)>>,
}

impl Game {
    fn addresses(&self) -> Arc<Addresses> {
        lock(&self.addresses).clone()
    }
    fn set_addresses(&self, addresses: Addresses) {
        *lock(&self.addresses) = Arc::new(addresses);
    }
    fn want(&self, id: &str) {
        let mut wanted = lock(&self.wanted);
        // The ones that were replaced long ago. An application can write avatars many times per second.
        if let Some(old) = wanted.iter().rposition(|w| w.1.elapsed() >= REPLACED_TIME) {
            wanted.drain(..old);
        }
        // The same one again only counts from now.
        wanted.pop_if(|last| last.0 == id);
        wanted.push((id.into(), Instant::now()));
    }
    /// How long ago the application has asked for this avatar.
    fn wanted(&self, id: &str) -> Option<Duration> {
        let wanted = lock(&self.wanted);
        let place = wanted.iter().rposition(|w| w.0 == id)?;
        let next = wanted.get(place + 1);
        let replaced = next.is_some_and(|next| next.1.elapsed() >= REPLACED_TIME);
        (!replaced).then(|| wanted[place].1.elapsed())
    }
    /// The avatar is worn: this question and the ones before it are answered.
    fn got(&self, id: &str) {
        let mut wanted = lock(&self.wanted);
        if let Some(place) = wanted.iter().rposition(|w| w.0 == id) {
            wanted.drain(..=place);
        }
    }
    fn next_write(&self) -> Option<Vec<u8>> {
        lock(&self.writes).pop_front()
    }
    /// All messages or none. `avatar`: the last one that they ask for.
    fn write(&self, messages: Vec<Vec<u8>>, avatar: Option<&str>) -> Result<()> {
        let mut writes = lock(&self.writes);
        if writes.len() + messages.len() > MAXIMUM_WRITES {
            return Err(Error::new(ErrorCode::QueueFull, "too many messages are waiting"));
        }
        // Before the message is sent: the game shows the ID at once.
        if let Some(id) = avatar {
            self.want(id);
        }
        writes.extend(messages);
        Ok(())
    }
}

fn open(
    handle: &Handle,
    name: &str,
    osc: SocketAddr,
    oscquery: Option<SocketAddr>,
    options: &VrchatOptions,
) -> Result<(ConnectionId, Arc<Game>)> {
    let game = Arc::new(Game { oscquery, ..Game::default() });
    let setup = Setup::new(ProtocolId::VRCHAT, osc, Delivery::Changes)
        .with_name(name)
        .with_formulas(VrchatOutput::formulas())
        .with_refresh(options.refresh)
        .with_config(options.config.clone())
        .internal_by_avatar(game.clone());
    let id = handle.open(setup, Box::new(Sender::new(osc, game.clone())?))?;
    Ok((id, game))
}

/// Looks for running games and connects to the ones that the filter allows. A game is known by its
/// address `/avatar/change`, not by its name. A second call replaces the options.
pub fn discover_vrchat(router: &Router, options: VrchatOptions) -> Result<()> {
    Network::of(&router.internal_handle())?.discover(options)
}

/// Connects to a known game. Without `oscquery` the avatar is unknown, so the face is not sent and
/// only [`osc_write_unchecked`] works. If the game stops, the connection waits for it.
pub fn connect_vrchat(
    router: &Router,
    osc: SocketAddr,
    oscquery: Option<SocketAddr>,
    options: VrchatOptions,
) -> Result<ConnectionId> {
    let handle = router.internal_handle();
    let network = Network::of(&handle)?;
    let (id, game) = open(&handle, "", osc, oscquery, &options)?;
    if let Some(oscquery) = oscquery {
        network.watch_known(id, game, oscquery, options.avatar_poll);
    }
    Ok(id)
}

/// Addresses that the game reports, with the last known values: a few seconds old. [`osc_read`] gives a
/// fresh one.
pub fn osc_nodes(router: &Router, connection: ConnectionId) -> Result<Vec<OscNode>> {
    let game = router.internal_handle().extension::<Game>(connection)?;
    let nodes = lock(&game.nodes).clone();
    Ok(nodes)
}

/// Puts messages in the write queue, in order. The address, the types and the access are checked.
/// Every message is sent once. "Sent" does not mean "applied": check it with a read.
pub fn osc_write(router: &Router, connection: ConnectionId, writes: &[OscWrite]) -> Result<()> {
    write(router, connection, writes, true)
}

/// Same as [`osc_write`], without the check of the address, the types and the access.
pub fn osc_write_unchecked(
    router: &Router,
    connection: ConnectionId,
    writes: &[OscWrite],
) -> Result<()> {
    write(router, connection, writes, false)
}

fn write(router: &Router, id: ConnectionId, writes: &[OscWrite], check: bool) -> Result<()> {
    let handle = router.internal_handle();
    let game = handle.extension::<Game>(id)?;
    let addresses = game.addresses();
    let (mut messages, mut tags) = (Vec::new(), Vec::new());
    for write in writes {
        if check {
            fits(&lock(&game.nodes), write)?;
        }
        if let Some(tag) = addresses.tag(&write.address) {
            match handle.is_sent(id, tag)? {
                // The next frame would replace the value.
                Some(true) => {
                    let text = "the face controls this address, disable its output first";
                    let message = format!("{}: {text}", write.address);
                    return Err(Error::new(ErrorCode::AddressInUse, message));
                }
                Some(false) => tags.push(tag),
                None => {}
            }
        }
        messages.push(osc::encode(write)?);
    }
    let avatar = writes.iter().rfind(|w| w.address == "/avatar/change");
    let avatar = match avatar.map(|w| w.values.as_slice()) {
        Some([OscValue::Text(id)]) => Some(id.as_str()),
        _ => None,
    };
    game.write(messages, avatar)?;
    handle.work(id, &tags)
}

fn fits(nodes: &[OscNode], write: &OscWrite) -> Result<()> {
    let wrong = |text: String| {
        Err(Error::new(ErrorCode::AddressMismatch, format!("{}: {text}", write.address)))
    };
    let Ok(place) = nodes.binary_search_by(|n| n.address.as_str().cmp(&write.address)) else {
        return wrong("the game does not have this address".into());
    };
    let node = &nodes[place];
    if !node.writable {
        return wrong("this address cannot be written".into());
    }
    let given: Vec<_> = write.values.iter().map(OscValue::value_type).collect();
    if given.is_empty() || given != node.types {
        return wrong(format!("the types are {:?}, not {given:?}", node.types));
    }
    Ok(())
}

/// Asks the game for a fresh value. The future does not need any particular runtime.
pub fn osc_read(
    router: &Router,
    connection: ConnectionId,
    address: &str,
    timeout: Duration,
) -> impl Future<Output = Result<OscReadResult>> + Send + use<> {
    let handle = router.internal_handle();
    let start = || {
        let game = handle.extension::<Game>(connection)?;
        let Some(oscquery) = game.oscquery else { return Ok(None) };
        Ok(Some(Network::of(&handle)?.read(game, oscquery, address.to_string(), timeout)))
    };
    let started = start();
    async move {
        let Some(answer) = started? else { return Ok(OscReadResult::NoConnection) };
        // Without an answer the thread of the network has ended.
        answer.await.map_err(|_| Error::new(ErrorCode::Closed, "the router is shut down"))
    }
}
