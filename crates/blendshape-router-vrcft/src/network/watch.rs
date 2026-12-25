//! Finds games, watches their avatars and notices when they are gone.
use super::osc::{Addresses, network_error};
use super::{Game, OscNode, OscReadResult, VrchatOptions, lock, open, oscquery};
use crate::{OscType, avatar};
use blendshape_router_core::internal::{Handle, Job, is_this_computer};
use blendshape_router_core::{ConnectionId, Error, ErrorCode, EventKind, ProtocolId, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::sleep;
use vrchat_osc::{ServiceType, VRChatOsc};

/// Time for one question about the avatar.
const ASK_TIME: Duration = Duration::from_secs(1);
/// How often a service that is not a connection is asked again, and after what silence a game is gone.
const SLOW_POLL: Duration = Duration::from_secs(5);
/// How often new network interfaces are looked for.
const INTERFACE_POLL: Duration = Duration::from_secs(10);
/// So long after a new avatar all addresses are read with every question: some can appear later. Then
/// every `SLOW_POLL`, in case that something was missed.
const LATE_ADDRESSES: Duration = Duration::from_secs(10);
/// While the avatar that the application wants is loading. VRChat has no avatar at all for 0.4 s then, and
/// this moment must be seen.
const LOADING_POLL: Duration = Duration::from_millis(100);
const LOADING_TIME: Duration = Duration::from_secs(60);

/// The avatar that is used for the face.
#[derive(Default)]
struct Worn {
    id: Option<String>,
    /// Only VRChat reports it.
    name: Option<String>,
    parameters: Vec<(String, Vec<OscType>)>,
}

/// The network side of one router.
pub(super) struct Network {
    handle: Handle,
    runtime: tokio::runtime::Handle,
    /// OSCQuery servers that already have a connection.
    used: Mutex<Vec<SocketAddr>>,
    /// Tells about every new search: it asks about refused and closed games again.
    searches: watch::Sender<()>,
}

/// Belongs to a connection while it is watched.
struct Used(Arc<Network>, SocketAddr);

impl Drop for Used {
    fn drop(&mut self) {
        lock(&self.0.used).retain(|server| *server != self.1);
    }
}

impl Network {
    pub(super) fn of(handle: &Handle) -> Result<Arc<Self>> {
        handle.global(ProtocolId::VRCHAT, "BlendshapeRouter VRChat", || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
            let runtime = runtime.map_err(network_error)?;
            let network = Self {
                handle: handle.clone(),
                runtime: runtime.handle().clone(),
                used: Mutex::default(),
                searches: watch::Sender::default(),
            };
            let (stop, stopped) = oneshot::channel::<()>();
            // When the thread ends, the runtime drops all tasks and their sockets.
            let body: Job = Box::new(move || drop(runtime.block_on(stopped)));
            Ok((network, body, Box::new(move || drop(stop))))
        })
    }

    /// Reads one address. The value also gets into the list of `osc_nodes`.
    pub(super) fn read(
        &self,
        game: Arc<Game>,
        server: SocketAddr,
        address: String,
        limit: Duration,
    ) -> oneshot::Receiver<OscReadResult> {
        let (sender, answer) = oneshot::channel();
        self.runtime.spawn(async move {
            let result = oscquery::read(server, &address, limit).await;
            if let OscReadResult::Values(values) = &result {
                let mut nodes = lock(&game.nodes);
                if let Some(node) = nodes.iter_mut().find(|n| n.address == address) {
                    node.values.clone_from(values);
                }
            }
            let _ = sender.send(result);
        });
        answer
    }

    fn use_server(self: &Arc<Self>, server: SocketAddr) -> Option<Used> {
        let mut used = lock(&self.used);
        if used.contains(&server) {
            return None;
        }
        used.push(server);
        Some(Used(self.clone(), server))
    }

    /// A connection to an address from the application. It stays when the game is gone.
    pub(super) fn watch_known(
        self: &Arc<Self>,
        id: ConnectionId,
        game: Arc<Game>,
        server: SocketAddr,
        poll: Duration,
    ) {
        let network = self.clone();
        let mut searches = self.searches.subscribe();
        self.runtime.spawn(async move {
            let used = network.use_server(server);
            let mut reported = false;
            while !network.is_gone(id) {
                let answered = network.watch(id, &game, server, poll).await;
                if network.is_gone(id) {
                    break;
                }
                if answered || !reported {
                    reported = true;
                    let error = Error::new(ErrorCode::Network, "the game does not answer");
                    network.handle.failed(id, &error);
                }
                network.handle.clear_avatar(id);
                sleep(poll).await;
            }
            // The application has closed it, so a search that already runs must not open it again.
            if used.is_some() {
                searches.mark_unchanged();
                network.leave_closed(server, searches).await;
            }
        });
    }

    fn is_gone(&self, id: ConnectionId) -> bool {
        self.handle.extension::<Game>(id).is_err()
    }

    /// Follows the avatar until the game does not answer any more or the connection is closed.
    /// Returns whether the game has answered at all.
    async fn watch(
        &self,
        id: ConnectionId,
        game: &Game,
        server: SocketAddr,
        poll: Duration,
    ) -> bool {
        let mut worn = Worn::default();
        let (mut last_answer, mut answered) = (Instant::now(), false);
        // When the avatar was new, and when all addresses were read.
        let (mut changed, mut read) = (Instant::now(), None::<Instant>);
        while !self.is_gone(id) {
            let start = Instant::now();
            let mut pause = poll;
            match oscquery::ask(server, "/avatar/change", "", ASK_TIME).await {
                Ok(node) => {
                    (last_answer, answered) = (Instant::now(), true);
                    let new = node.as_ref().and_then(oscquery::avatar_id);
                    if node.is_none() && worn.id.is_some() {
                        worn = Worn::default();
                        self.handle.clear_avatar(id);
                    }
                    let other = new.is_some() && new != worn.id;
                    let wanted = new.as_ref().filter(|_| other && worn.id.is_some());
                    let wanted = wanted.and_then(|id| game.wanted(id));
                    let loading = wanted.is_some_and(|time| time < LOADING_TIME);
                    let often = loading || changed.elapsed() < LATE_ADDRESSES;
                    if loading {
                        pause = LOADING_POLL.min(poll);
                    }
                    let period = if often { poll } else { SLOW_POLL };
                    let is_time = read.is_none_or(|t| t.elapsed() >= period);
                    if ((other && wanted.is_none()) || is_time)
                        && let Ok(Some(root)) = oscquery::ask(server, "/", "", ASK_TIME).await
                    {
                        read = Some(start);
                        if self.look(id, game, &root, &mut worn) {
                            changed = Instant::now();
                        }
                    }
                }
                // One lost answer says nothing: the game can be busy with loading.
                Err(_) if last_answer.elapsed() >= SLOW_POLL => return answered,
                Err(_) => {}
            }
            sleep(pause.saturating_sub(start.elapsed())).await;
        }
        answered
    }

    /// Compares all addresses with the avatar that is used. Returns whether there is a new one.
    fn look(&self, id: ConnectionId, game: &Game, root: &Value, worn: &mut Worn) -> bool {
        let nodes = oscquery::nodes(root);
        let parameters = writable(&nodes);
        *lock(&game.nodes) = nodes;
        let find = |address| oscquery::find(root, address).and_then(oscquery::avatar_id);
        let (new, name) = (find("/avatar/change"), find("/avatar/name"));
        let Some(new) = new else { return false };
        let other = worn.id.as_ref() != Some(&new);
        let same_body = name.is_some() && name == worn.name && parameters == worn.parameters;
        // VRChat shows an ID that was written at once, before the avatar is loaded, and leaves it there
        // even if it refuses the avatar.
        if other && worn.id.is_some() && same_body && game.wanted(&new).is_some() {
            return false;
        }
        if !other && parameters == worn.parameters {
            return false;
        }
        game.got(&new);
        self.use_avatar(id, game, &new, &parameters);
        *worn = Worn { id: Some(new), name, parameters };
        true
    }

    fn use_avatar(
        &self,
        id: ConnectionId,
        game: &Game,
        avatar: &str,
        list: &[(String, Vec<OscType>)],
    ) {
        let list = list.iter().map(|(address, types)| (address.as_str(), types.as_slice()));
        let list: Vec<_> = list.collect();
        let first = game.addresses().end();
        let mut layout = avatar::layout(&list);
        layout.messages.iter_mut().for_each(|m| m.tag += first);
        game.set_addresses(Addresses::new(first, list));
        self.handle.set_avatar(id, avatar, layout);
    }

    // ---- Discovery.

    pub(super) fn discover(self: &Arc<Self>, options: VrchatOptions) -> Result<()> {
        let (stop, stopped) = watch::channel(false);
        let stop = move || {
            let _ = stop.send(true);
        };
        if let Some(old) = self.handle.set_discovery(ProtocolId::VRCHAT, stop)? {
            old();
        }
        self.searches.send_replace(());
        let network = self.clone();
        self.runtime.spawn(async move { network.find(options, stopped).await });
        Ok(())
    }

    /// Follows the services in the network and starts a task for each.
    async fn find(self: Arc<Self>, options: VrchatOptions, mut stopped: watch::Receiver<bool>) {
        let (sender, mut found) = mpsc::unbounded_channel();
        // `vrchat_osc` listens to one interface.
        let mut listeners: HashMap<IpAddr, VRChatOsc> = HashMap::new();
        let mut services: HashMap<String, Arc<Mutex<Vec<SocketAddr>>>> = HashMap::new();
        let mut reported = false;
        loop {
            let interfaces = if_addrs::get_if_addrs().unwrap_or_default();
            let own: Vec<_> = interfaces.iter().map(|i| i.ip()).filter(IpAddr::is_ipv4).collect();
            listeners.retain(|ip, _| own.contains(ip));
            for ip in own {
                let Entry::Vacant(place) = listeners.entry(ip) else { continue };
                match VRChatOsc::new(Some(ip)).await {
                    Ok(listener) => {
                        let sender = sender.clone();
                        let report = move |service| drop(sender.send(service));
                        listener.on_connect(report).await;
                        place.insert(listener);
                    }
                    // Usual for an interface without multicast. If all fail, there is an event.
                    Err(error) => log::info!("no search for VRChat on {ip}: {error}"),
                }
            }
            if listeners.is_empty() && !std::mem::replace(&mut reported, true) {
                let message = "the search for VRChat cannot listen to the network, port 5353";
                let request = self.handle.request(
                    ProtocolId::VRCHAT,
                    String::new(),
                    ([0, 0, 0, 0], 5353).into(),
                    true,
                );
                let error = Error::new(ErrorCode::Network, message);
                self.handle.report(&request, EventKind::Failed, Some(&error));
            }
            let again = sleep(INTERFACE_POLL);
            tokio::pin!(again);
            loop {
                tokio::select! {
                    () = &mut again => break,
                    _ = stopped.changed() => return,
                    Some(service) = found.recv() => {
                        let ServiceType::OscQuery(service) = service else { continue };
                        let name = service.name().to_string();
                        // One game is seen on several interfaces with different addresses.
                        if let Some(known) = services.get(&name) {
                            let mut known = lock(known);
                            if !known.contains(&service.addr()) {
                                // The newest first: the game was started again.
                                known.insert(0, service.addr());
                            }
                            continue;
                        }
                        let addresses = Arc::new(Mutex::new(vec![service.addr()]));
                        services.insert(name.clone(), addresses.clone());
                        let (network, options) = (self.clone(), options.clone());
                        let stopped = stopped.clone();
                        self.runtime.spawn(async move {
                            network.follow(name, addresses, options, stopped).await;
                        });
                    }
                }
            }
        }
    }

    #[cfg(test)]
    pub(super) fn follow_for_test(
        self: &Arc<Self>,
        services: impl Iterator<Item = (String, SocketAddr)>,
        options: VrchatOptions,
    ) -> watch::Sender<bool> {
        self.searches.send_replace(());
        let (stop, stopped) = watch::channel(false);
        for (name, server) in services {
            let addresses = Arc::new(Mutex::new(vec![server]));
            let task = self.clone().follow(name, addresses, options.clone(), stopped.clone());
            self.runtime.spawn(task);
        }
        stop
    }

    /// Everything about one found service: is it a game, may we connect, and until when.
    async fn follow(
        self: Arc<Self>,
        name: String,
        addresses: Arc<Mutex<Vec<SocketAddr>>>,
        options: VrchatOptions,
        stopped: watch::Receiver<bool>,
    ) {
        let mut silent = 0;
        loop {
            if *stopped.borrow() || self.handle.is_closed() {
                return;
            }
            // Other programs with OSCQuery do not have this address.
            let list = lock(&addresses).clone();
            let mut game = None;
            silent += 1;
            for server in list {
                match oscquery::ask(server, "/avatar/change", "", ASK_TIME).await {
                    Ok(Some(_)) => game = Some(server),
                    Ok(None) => {}
                    Err(_) => continue,
                }
                silent = 0;
                break;
            }
            if let Some(server) = game
                && let Some(_used) = self.use_server(server)
                && !*stopped.borrow()
            {
                self.connect(&name, server, &options, &stopped).await;
            }
            // After a minute without an answer the program has probably ended.
            sleep(if silent < 12 { SLOW_POLL } else { 6 * SLOW_POLL }).await;
        }
    }

    /// Returns when the game is gone or a new search has started. Until then the answer of the filter is
    /// remembered.
    async fn connect(
        self: &Arc<Self>,
        name: &str,
        server: SocketAddr,
        options: &VrchatOptions,
        stopped: &watch::Receiver<bool>,
    ) {
        let here = is_this_computer(server.ip());
        let Ok(Some(info)) = oscquery::ask(server, "/", "?HOST_INFO", ASK_TIME).await else {
            return;
        };
        let osc = oscquery::osc_address(&info, server, here);
        // The application has already connected to it by its address.
        let connections = self.handle.connections().unwrap_or_default();
        let is_known = |c: &blendshape_router_core::ConnectionInfo| {
            c.protocol == ProtocolId::VRCHAT && c.address == osc
        };
        let mut searches = self.searches.subscribe();
        if let Some(known) = connections.iter().find(|c| is_known(c)) {
            while !self.is_gone(known.id) {
                if *stopped.borrow() {
                    return;
                }
                sleep(options.avatar_poll).await;
            }
            // After its end it stays closed, like one that was found.
            searches.mark_unchanged();
            return self.leave_closed(server, searches).await;
        }
        if *stopped.borrow() {
            return;
        }
        let request = self.handle.request(ProtocolId::VRCHAT, name.into(), osc, here);
        let (sender, answer) = oneshot::channel();
        self.handle.ask(request.clone(), move |decision| drop(sender.send(decision)));
        let decision = match tokio::time::timeout(Handle::CALLBACK_TIME, answer).await {
            Ok(Ok(decision)) => decision,
            Ok(Err(_)) => return, // The router is shut down.
            Err(_) => Err(Handle::no_answer()),
        };
        // After a stop nobody waits for the answer.
        if *stopped.borrow() {
            return;
        }
        if self.handle.is_allowed(&request, decision) {
            match open(&self.handle, name, osc, Some(server), options) {
                Ok((id, game)) => {
                    self.watch(id, &game, server, options.avatar_poll).await;
                    // If the application has closed it, it is not opened again while the game runs.
                    if self.handle.close(id, "the game does not answer") || self.handle.is_closed()
                    {
                        return;
                    }
                    // Only a search that starts after this moment opens it again.
                    searches.mark_unchanged();
                }
                Err(error) => self.handle.report(&request, EventKind::Failed, Some(&error)),
            }
        }
        self.leave_closed(server, searches).await;
    }

    /// Returns when the game is gone or a new search has started.
    async fn leave_closed(&self, server: SocketAddr, mut searches: watch::Receiver<()>) {
        let mut failures = 0;
        while failures < 2 && !self.handle.is_closed() {
            tokio::select! {
                () = sleep(SLOW_POLL) => {}
                _ = searches.changed() => return,
            }
            let answer = oscquery::ask(server, "/avatar/change", "", ASK_TIME).await;
            failures = if answer.is_ok() { 0 } else { failures + 1 };
        }
    }
}

fn writable(nodes: &[OscNode]) -> Vec<(String, Vec<OscType>)> {
    // The address of the native face is always there, this switch belongs to the avatar.
    let is_full = |n: &OscNode| n.address == "/avatar/avatarfullfacetracking" && n.is_on();
    let has_face = nodes.iter().any(is_full);
    let fits = nodes.iter().filter(|n| n.writable && !n.types.is_empty());
    let fits = fits.filter(|n| has_face || n.address != avatar::FACE);
    fits.map(|n| (n.address.clone(), n.types.clone())).collect()
}
