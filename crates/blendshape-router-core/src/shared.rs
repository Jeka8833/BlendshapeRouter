//! The state of a router. `Router` is the public side of it, `Handle` the side for the protocol crates.
use crate::delivery::after;
use crate::input::InputState;
use crate::threads::{Job, Threads, lock};
use crate::view::{Layout, View};
use crate::worker::{self, Link, Worker};
use crate::{
    AvatarRequest, ConnectionConfig, ConnectionId, ConnectionInfo, ConnectionRequest,
    ConnectionState, Decision, Error, ErrorCode, Event, EventKind, Formulas, OutputId, Protocol,
    ProtocolId, Result, Setup, Timestamp, plan,
};
use std::any::Any;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// The queue of events keeps so many.
const MAXIMUM_EVENTS: usize = 1024;
/// A callback must answer in this time.
pub(crate) const CALLBACK_TIME: Duration = Duration::from_secs(2);
/// A shutdown waits for the threads not longer than this.
const SHUTDOWN_TIME: Duration = Duration::from_secs(1);

type Extension = Arc<dyn Any + Send + Sync>;
type Filter = Arc<dyn Fn(&ConnectionRequest) -> Result<Decision> + Send + Sync>;
type Configurator = Arc<dyn Fn(&AvatarRequest) -> Result<ConnectionConfig> + Send + Sync>;

struct Connection {
    info: ConnectionInfo,
    config: ConnectionConfig,
    formulas: Option<&'static Formulas>,
    /// `None`: the avatar is not known.
    layout: Option<Arc<Layout>>,
    /// The avatar callback has not answered yet.
    waits: bool,
    /// Changes with every avatar. An answer for an older one is dropped.
    avatar_version: u64,
    /// Changes with every new calculation. An older one cannot replace a newer one.
    view_version: u64,
    link: Arc<Link>,
    extension: Option<Extension>,
}

#[derive(Default)]
pub(crate) struct State {
    closed: bool,
    pub(crate) input: InputState,
    connections: BTreeMap<u64, Connection>,
    next_connection: u64,
    pub(crate) filter: Option<Filter>,
    pub(crate) configurator: Option<Configurator>,
    callbacks: Option<Sender<Job>>,
    /// One object of a protocol crate for the whole router, by protocol.
    globals: HashMap<i32, Extension>,
    /// Called when a discovery is stopped, by protocol.
    discoveries: HashMap<i32, Job>,
    /// Called at a shutdown.
    closers: Vec<Job>,
}

#[derive(Default)]
pub(crate) struct Shared {
    state: Mutex<State>,
    events: Mutex<Events>,
    threads: Threads,
}

#[derive(Default)]
struct Events {
    queue: VecDeque<Event>,
    /// The oldest events were dropped since the last poll.
    lost: bool,
}

pub(crate) fn event(kind: EventKind) -> Event {
    Event {
        kind,
        connection: None,
        protocol: None,
        name: String::new(),
        address: None,
        avatar_id: None,
        error: None,
        message: String::new(),
    }
}

impl Connection {
    fn event(&self, kind: EventKind) -> Event {
        let ConnectionInfo { id, protocol, name, address, avatar_id, .. } = self.info.clone();
        Event {
            connection: Some(id),
            protocol: Some(protocol),
            name,
            address: Some(address),
            avatar_id: avatar_id.filter(|_| kind == EventKind::AvatarChanged),
            ..event(kind)
        }
    }
    /// The outputs of the avatar that are sent.
    fn is_sent(&self, output: OutputId) -> bool {
        self.layout.as_ref().is_some_and(|layout| layout.is_sent(output, &self.config))
    }
}

fn not_found() -> Error {
    Error::new(ErrorCode::NotFound, "no such connection")
}

impl Shared {
    /// The state, or the error `Closed`.
    pub(crate) fn state(&self) -> Result<MutexGuard<'_, State>> {
        let state = lock(&self.state);
        if state.closed {
            return Err(Error::new(ErrorCode::Closed, "the router is shut down"));
        }
        Ok(state)
    }

    // ---- Events.

    pub(crate) fn push(&self, event: Event) {
        let Event { kind, name, address, message, .. } = &event;
        let level = if *kind == EventKind::Failed { log::Level::Warn } else { log::Level::Info };
        log::log!(level, "{kind:?} {name} {address:?} {message}");
        let mut events = lock(&self.events);
        events.queue.push_back(event);
        if events.queue.len() > MAXIMUM_EVENTS {
            events.queue.pop_front();
            events.lost = true;
        }
    }
    pub(crate) fn poll_events(&self, maximum: usize) -> Vec<Event> {
        let mut events = lock(&self.events);
        let mut result = Vec::new();
        if maximum > 0 && std::mem::take(&mut events.lost) {
            result.push(event(EventKind::EventsLost));
        }
        let count = events.queue.len().min(maximum - result.len());
        result.extend(events.queue.drain(..count));
        result
    }
    fn push_for(&self, id: ConnectionId, change: impl FnOnce(&mut Event)) {
        let event = self.state().ok().and_then(|state| {
            let connection = state.connections.get(&id.number())?;
            let mut event = connection.event(EventKind::Failed);
            change(&mut event);
            Some(event)
        });
        event.into_iter().for_each(|event| self.push(event));
    }
    pub(crate) fn connection_failed(&self, id: ConnectionId, error: &Error) {
        self.push_for(id, |event| {
            (event.error, event.message) = (Some(error.code()), error.message().into());
        });
    }

    // ---- Connections.

    pub(crate) fn add(
        self: &Arc<Self>,
        setup: Setup,
        protocol: Box<dyn Protocol>,
    ) -> Result<ConnectionId> {
        let Setup { formulas, config, fits, by_avatar, extension, .. } = setup.clone();
        formulas.map_or(Ok(()), |f| plan::check(f, &config))?;
        let layout = formulas.filter(|_| !by_avatar).map(|formulas| {
            let mut layout = Layout::all(formulas);
            layout.messages.retain(|m| fits(m.output));
            Arc::new(layout)
        });
        let view = match (&layout, formulas) {
            (Some(layout), Some(formulas)) => Some(View::new(formulas, layout, &config)?),
            _ => None,
        };
        let link = Arc::new(Link::default());
        let mut state = self.state()?;
        let id = ConnectionId::new(state.next_connection + 1);
        let worker = Worker {
            id,
            shared: self.clone(),
            link: link.clone(),
            protocol,
            kind: setup.delivery,
            refresh: setup.refresh,
        };
        // Before the thread starts: otherwise it could send first that there is no face.
        if let Some(view) = view {
            link.use_view(view, |_| false);
        }
        if let Some((inputs, time)) = state.input.current() {
            link.submit(inputs, time);
        }
        let start = self.threads.start("BlendshapeRouter connection", || worker::run(worker));
        start.map_err(|e| Error::new(ErrorCode::Internal, format!("no thread: {e}")))?;
        state.next_connection += 1;
        let info = ConnectionInfo {
            id,
            protocol: setup.protocol,
            name: setup.name,
            address: setup.address,
            state: if by_avatar { ConnectionState::Preparing } else { ConnectionState::Active },
            avatar_id: None,
        };
        let connection = Connection {
            info,
            config,
            formulas,
            layout,
            waits: false,
            avatar_version: 0,
            view_version: 0,
            link,
            extension,
        };
        self.push(connection.event(EventKind::Connected));
        state.connections.insert(id.number(), connection);
        Ok(id)
    }

    pub(crate) fn close(&self, id: ConnectionId, message: &str) -> bool {
        let Ok(mut state) = self.state() else { return false };
        let Some(connection) = state.connections.remove(&id.number()) else { return false };
        connection.link.close();
        let event = connection.event(EventKind::Disconnected);
        self.push(Event { message: message.into(), ..event });
        true
    }

    fn with<T>(&self, id: ConnectionId, action: impl FnOnce(&mut Connection) -> T) -> Result<T> {
        self.state()?.connections.get_mut(&id.number()).map(action).ok_or_else(not_found)
    }

    pub(crate) fn infos(&self) -> Result<Vec<ConnectionInfo>> {
        Ok(self.state()?.connections.values().map(|c| c.info.clone()).collect())
    }
    pub(crate) fn config(&self, id: ConnectionId) -> Result<ConnectionConfig> {
        self.with(id, |c| c.config.clone())
    }
    pub(crate) fn link(&self, id: ConnectionId) -> Result<Arc<Link>> {
        self.with(id, |c| c.link.clone())
    }
    pub(crate) fn outputs(&self, id: ConnectionId) -> Result<Vec<OutputId>> {
        self.with(id, |c| {
            let all = c.layout.as_ref().map_or_else(Vec::new, |layout| layout.outputs());
            all.into_iter().filter(|output| c.is_sent(*output)).collect()
        })
    }

    /// Gives new inputs to all connections. The state is locked, so the order of frames is kept.
    pub(crate) fn spread(state: &State) {
        if let Some((inputs, time)) = state.input.current() {
            for connection in state.connections.values() {
                connection.link.submit(inputs, time);
            }
        }
    }

    /// Gives the inputs to all connections after a part of them was cleared.
    pub(crate) fn spread_cleared(state: &State) {
        if let Some((inputs, _)) = state.input.current() {
            state.connections.values().for_each(|connection| connection.link.clear(inputs));
        }
    }

    // ---- Settings and avatars.

    pub(crate) fn configure(
        self: &Arc<Self>,
        id: ConnectionId,
        config: ConnectionConfig,
    ) -> Result<()> {
        let mut state = self.state()?;
        let connection = state.connections.get_mut(&id.number()).ok_or_else(not_found)?;
        connection.formulas.map_or(Ok(()), |f| plan::check(f, &config))?;
        let old = std::mem::replace(&mut connection.config, config.clone());
        connection.link.set_smoothing(config.gain(), config.drift());
        let only_smoothing = old.with_smoothing(config.gain(), config.drift())? == config;
        // While the callback thinks, nothing is sent. Its answer replaces everything.
        if only_smoothing || connection.waits || connection.layout.is_none() {
            return Ok(());
        }
        connection.view_version += 1;
        let version = connection.view_version;
        drop(state);
        // The matrices are built aside, so that no frame waits for them.
        let shared = self.clone();
        let build = move || shared.build(id, version);
        let start = self.threads.start("BlendshapeRouter settings", build);
        start.map_err(|e| Error::new(ErrorCode::Internal, format!("no thread: {e}")))
    }

    /// Builds the calculation for the current settings and gives it to the worker.
    fn build(&self, id: ConnectionId, version: u64) {
        let task = self.with(id, |c| Some((c.formulas?, c.layout.clone()?, c.config.clone())));
        let Ok(Some((formulas, layout, config))) = task else { return };
        let view = View::new(formulas, &layout, &config);
        let install = |c: &mut Connection, view| {
            if c.view_version != version {
                return; // Newer settings are on the way.
            }
            c.info.state = ConnectionState::Active;
            // Addresses that the application writes stay with it while their output is disabled.
            let is_off =
                |tag: u32| layout.messages.iter().any(|m| m.tag == tag && !c.is_sent(m.output));
            c.link.use_view(view, is_off);
            c.link.set_smoothing(c.config.gain(), c.config.drift());
        };
        match view {
            Ok(view) => drop(self.with(id, |c| install(c, view))),
            Err(error) => self.connection_failed(id, &error),
        }
    }

    /// The receiver has a new avatar. Asks the callback for its settings.
    fn set_avatar(self: &Arc<Self>, id: ConnectionId, avatar_id: &str, layout: Layout) {
        let outputs = layout.outputs();
        let task = self.state().ok().and_then(|mut state| {
            let configurator = state.configurator.clone();
            let connection = state.connections.get_mut(&id.number())?;
            connection.avatar_version += 1;
            connection.view_version += 1;
            connection.layout = Some(Arc::new(layout));
            connection.info.avatar_id = Some(avatar_id.into());
            connection.info.state = ConnectionState::Preparing;
            connection.waits = configurator.is_some();
            let limit = i64::try_from(CALLBACK_TIME.as_nanos()).unwrap_or(i64::MAX);
            let deadline = connection.waits.then(|| after(Timestamp::now(), limit));
            connection.link.wait_for_view(deadline);
            self.push(connection.event(EventKind::AvatarChanged));
            Some((configurator, connection.avatar_version, connection.view_version))
        });
        let Some((configurator, avatar_version, view_version)) = task else { return };
        let Some(configurator) = configurator else { return self.build(id, view_version) };
        let request = AvatarRequest { connection: id, avatar_id: avatar_id.into(), outputs };
        let shared = self.clone();
        self.call_back(Box::new(move || {
            // The avatar can change while the job waits: then nobody needs the answer.
            let current = |c: &mut Connection| c.avatar_version == avatar_version;
            if shared.with(id, current).is_ok_and(|current| current) {
                let answer = call(|| configurator(&request));
                shared.avatar_answer(id, avatar_version, answer);
            }
        }));
    }

    /// The avatar is gone: nothing is sent until the next one.
    fn clear_avatar(&self, id: ConnectionId) {
        let _ = self.with(id, |c| {
            c.avatar_version += 1;
            c.view_version += 1;
            (c.layout, c.waits) = (None, false);
            (c.info.avatar_id, c.info.state) = (None, ConnectionState::Preparing);
            c.link.wait_for_view(None);
        });
    }

    fn avatar_answer(&self, id: ConnectionId, avatar: u64, answer: Result<ConnectionConfig>) {
        let formulas = self.with(id, |c| c.formulas).ok().flatten();
        let checked = answer.and_then(|config| {
            formulas.map_or(Ok(()), |f| plan::check(f, &config)).map(|()| config)
        });
        let (config, error) = match checked {
            Ok(config) => (config, None),
            Err(error) => (ConnectionConfig::default(), Some(error)),
        };
        let version = self.with(id, |c| {
            // A late answer still counts if the avatar is the same. A late error does not.
            if c.avatar_version != avatar || error.is_some() && !c.waits {
                return None;
            }
            (c.config, c.waits) = (config, false);
            c.view_version += 1;
            Some(c.view_version)
        });
        if let Ok(Some(version)) = version {
            if let Some(error) = error {
                let message = format!("the avatar callback failed: {}", error.message());
                self.connection_failed(id, &Error::new(ErrorCode::Callback, message));
            }
            self.build(id, version);
        } else {
            log::info!("an answer for an old avatar was dropped");
        }
    }

    /// The callback has not answered in time.
    pub(crate) fn avatar_is_late(&self, id: ConnectionId) {
        let avatar = self.with(id, |c| c.waits.then_some(c.avatar_version));
        if let Ok(Some(avatar)) = avatar {
            let error = Error::new(ErrorCode::Callback, "no answer in 2 s");
            self.avatar_answer(id, avatar, Err(error));
        }
    }

    // ---- Tests.

    pub(crate) fn start_test(&self, id: ConnectionId, output: OutputId) -> Result<()> {
        let task = self.with(id, |c| {
            let layout = c.layout.clone()?;
            Some((c.formulas?, layout, c.config.clone(), c.avatar_version))
        })?;
        let Some((formulas, layout, config, avatar)) = task else {
            return Err(Error::new(ErrorCode::Unsupported, "there is no avatar yet"));
        };
        if !layout.messages.iter().any(|m| m.output == output) {
            return Err(Error::new(ErrorCode::NotFound, "the connection has no such output"));
        }
        let view = View::new_test(formulas, &layout, &config, output)?;
        // The avatar can have changed meanwhile. A new one stops a test, so this one has already ended.
        self.with(id, |c| {
            if c.avatar_version == avatar {
                c.link.start_test(view);
            }
        })
    }

    // ---- Callbacks.

    /// Runs the job in the thread for callbacks. The library holds no lock during it.
    fn call_back(&self, job: Job) {
        let Ok(mut state) = self.state() else { return };
        if state.callbacks.is_none() {
            state.callbacks = self.threads.start_callbacks().ok();
        }
        if let Some(callbacks) = &state.callbacks {
            let _ = callbacks.send(job);
        }
    }

    /// Asks the filter of the application about a found program. Without a filter only this computer
    /// is allowed. `answer` is called at once or from the thread for callbacks.
    fn ask(
        self: &Arc<Self>,
        request: ConnectionRequest,
        answer: impl FnOnce(Result<Decision>) + Send + 'static,
    ) {
        let filter = self.state().ok().and_then(|state| state.filter.clone());
        let Some(filter) = filter else {
            let decision = if request.this_computer { Decision::Allow } else { Decision::Deny };
            return answer(Ok(decision));
        };
        self.call_back(Box::new(move || answer(call(|| filter(&request)))));
    }

    // ---- End.

    pub(crate) fn stop_discovery(&self, protocol: ProtocolId) -> Result<()> {
        let stop = self.state()?.discoveries.remove(&protocol.number());
        stop.into_iter().for_each(|stop| stop());
        Ok(())
    }

    pub(crate) fn shutdown(&self) {
        let state = {
            let mut state = lock(&self.state);
            if state.closed {
                return;
            }
            std::mem::replace(&mut *state, State { closed: true, ..State::default() })
        };
        let State { connections, discoveries, closers, callbacks, .. } = state;
        for connection in connections.values() {
            connection.link.close();
        }
        discoveries.into_values().chain(closers).for_each(|stop| stop());
        // Without the sender the thread for callbacks ends.
        drop(callbacks);
        self.threads.wait(SHUTDOWN_TIME);
    }
}

/// Calls the code of the application. A panic becomes an error.
fn call<T>(body: impl FnOnce() -> Result<T>) -> Result<T> {
    let panicked = |_| Err(Error::new(ErrorCode::Callback, "the callback has panicked"));
    catch_unwind(AssertUnwindSafe(body)).unwrap_or_else(panicked)
}

/// Whether the address belongs to this computer.
pub fn is_this_computer(ip: IpAddr) -> bool {
    // Only an own address can be bound.
    ip.is_loopback() || UdpSocket::bind((ip, 0)).is_ok()
}

/// Access for the protocol crates of this project. Does not keep the router alive for the application:
/// after a shutdown every method gives the error `Closed` or does nothing.
#[derive(Clone)]
pub struct Handle(Arc<Shared>);

impl Handle {
    pub(crate) fn new(shared: &Arc<Shared>) -> Self {
        Self(shared.clone())
    }
    /// The router is shut down.
    pub fn is_closed(&self) -> bool {
        self.0.state().is_err()
    }
    /// See `Router::add_connection`.
    pub fn open(&self, setup: Setup, protocol: Box<dyn Protocol>) -> Result<ConnectionId> {
        self.0.add(setup, protocol)
    }
    /// Closes a connection that is lost.
    pub fn close(&self, id: ConnectionId, message: &str) -> bool {
        self.0.close(id, message)
    }
    /// The open connections.
    pub fn connections(&self) -> Result<Vec<ConnectionInfo>> {
        self.0.infos()
    }
    /// The extension from `Setup::internal_extension` or `Setup::internal_by_avatar`.
    pub fn extension<T: Any + Send + Sync>(&self, id: ConnectionId) -> Result<Arc<T>> {
        let extension = self.0.with(id, |c| c.extension.clone())?;
        let other = || Error::new(ErrorCode::Unsupported, "the connection has another protocol");
        extension.and_then(|e| e.downcast().ok()).ok_or_else(other)
    }
    /// The receiver has a new avatar with these messages.
    pub fn set_avatar(&self, id: ConnectionId, avatar_id: &str, layout: Layout) {
        self.0.set_avatar(id, avatar_id, layout);
    }
    /// The avatar is not known any more.
    pub fn clear_avatar(&self, id: ConnectionId) {
        self.0.clear_avatar(id);
    }
    /// The tag is sent by the connection now. `None`: there is no such tag.
    pub fn is_sent(&self, id: ConnectionId, tag: u32) -> Result<Option<bool>> {
        self.0.with(id, |c| {
            let message = c.layout.as_ref()?.messages.iter().find(|m| m.tag == tag)?;
            Some(c.is_sent(message.output))
        })
    }
    /// Wakes the worker, it calls `Protocol::internal_work`. The application writes `tags` by itself.
    pub fn work(&self, id: ConnectionId, tags: &[u32]) -> Result<()> {
        self.0.link(id).map(|link| link.work(tags))
    }
    /// A question for `ask`.
    pub fn request(
        &self,
        protocol: ProtocolId,
        name: String,
        address: SocketAddr,
        this_computer: bool,
    ) -> ConnectionRequest {
        ConnectionRequest { protocol, name, address, this_computer }
    }
    /// See `Shared::ask`. The caller waits not longer than `CALLBACK_TIME`.
    pub fn ask(
        &self,
        request: ConnectionRequest,
        answer: impl FnOnce(Result<Decision>) + Send + 'static,
    ) {
        self.0.ask(request, answer);
    }
    /// Reports a refusal of `ask`. Returns whether the connection may be opened.
    pub fn is_allowed(&self, request: &ConnectionRequest, decision: Result<Decision>) -> bool {
        match decision {
            Ok(Decision::Allow) => return true,
            Ok(_) => self.report(request, EventKind::Denied, None),
            Err(error) => {
                let text = format!("the connection filter failed: {}", error.message());
                let error = Error::new(ErrorCode::Callback, text);
                self.report(request, EventKind::Failed, Some(&error));
            }
        }
        false
    }
    /// The answer of a filter that needs more than [`CALLBACK_TIME`](Self::CALLBACK_TIME).
    pub fn no_answer() -> Error {
        Error::new(ErrorCode::Callback, "no answer in 2 s")
    }
    /// How long a callback can take.
    pub const CALLBACK_TIME: Duration = CALLBACK_TIME;
    /// Adds an event about a program that is not a connection.
    pub fn report(&self, request: &ConnectionRequest, kind: EventKind, error: Option<&Error>) {
        let ConnectionRequest { protocol, name, address, .. } = request.clone();
        self.0.push(Event {
            protocol: Some(protocol),
            name,
            address: Some(address),
            error: error.map(Error::code),
            message: error.map_or(String::new(), |e| e.message().into()),
            ..event(kind)
        });
    }
    /// Adds the event `Failed` for a connection.
    pub fn failed(&self, id: ConnectionId, error: &Error) {
        self.0.connection_failed(id, error);
    }
    /// The object of a protocol for the whole router. The first time `make` gives it together with the
    /// body of its thread, that a shutdown waits for, and with a function that ends the thread.
    pub fn global<T: Any + Send + Sync>(
        &self,
        protocol: ProtocolId,
        name: &str,
        make: impl FnOnce() -> Result<(T, Job, Job)>,
    ) -> Result<Arc<T>> {
        let mut state = self.0.state()?;
        let internal = |text: String| Error::new(ErrorCode::Internal, text);
        if let Some(old) = state.globals.get(&protocol.number()) {
            let old = old.clone().downcast();
            return old.map_err(|_| internal("two objects for one protocol".into()));
        }
        let (object, body, stop) = make()?;
        let start = self.0.threads.start(name, body);
        start.map_err(|e| internal(format!("no thread: {e}")))?;
        let object = Arc::new(object);
        state.closers.push(stop);
        state.globals.insert(protocol.number(), object.clone());
        Ok(object)
    }
    /// Remembers how to stop the discovery of a protocol. Returns the old one.
    pub fn set_discovery(
        &self,
        protocol: ProtocolId,
        stop: impl FnOnce() + Send + 'static,
    ) -> Result<Option<Job>> {
        Ok(self.0.state()?.discoveries.insert(protocol.number(), Box::new(stop)))
    }
}
