use crate::shared::{Handle, Shared};
use crate::{
    AvatarRequest, Chain, ConnectionConfig, ConnectionId, ConnectionInfo, ConnectionRequest,
    Decision, Diagnostics, Error, ErrorCode, Event, OutputId, Parameter, Protocol, ProtocolId,
    Result, Setup, SourceId, Timestamp,
};
use std::sync::Arc;

/// Takes frames, calculates the outputs of every connection and sends them.
///
/// All methods can be called from any thread and from the callbacks. No method waits for the
/// network, the solver or a callback; only [`Router::shutdown`] waits for the threads, at most 1 s.
#[derive(Default)]
pub struct Router {
    shared: Arc<Shared>,
}

impl Router {
    /// Creates a router without connections.
    pub fn new() -> Self {
        Self::default()
    }

    /// Only for the protocol crates of this project.
    #[doc(hidden)]
    pub fn internal_handle(&self) -> Handle {
        Handle::new(&self.shared)
    }

    /// Describes what one device or tracker gives and in which order.
    ///
    /// In a frame a number takes one value and a rotation takes four: x, y, z, w.
    pub fn add_source(&self, parameters: &[Parameter]) -> Result<SourceId> {
        self.shared.state()?.input.add_source(parameters)
    }

    /// Gives a frame with the current time.
    pub fn submit(&self, source: SourceId, values: &[f32]) -> Result<()> {
        let mut state = self.shared.state()?;
        let time = state.input.next_time(Timestamp::now());
        state.input.submit(source, time, values)?;
        Shared::spread(&state);
        Ok(())
    }

    /// Gives a frame with the time of capture. The time must not go back, for all sources together.
    pub fn submit_at(&self, source: SourceId, time: Timestamp, values: &[f32]) -> Result<()> {
        check_clock(time, Timestamp::now())?;
        let mut state = self.shared.state()?;
        state.input.submit(source, time, values)?;
        Shared::spread(&state);
        Ok(())
    }

    /// Returns parameters to "no data": they are calculated from related ones or become 0.
    pub fn clear(&self, parameters: &[Parameter]) -> Result<()> {
        let mut state = self.shared.state()?;
        state.input.clear(parameters);
        Shared::spread_cleared(&state);
        Ok(())
    }

    /// Returns all parameters to "no data".
    pub fn clear_all(&self) -> Result<()> {
        self.clear(&Parameter::ALL)
    }

    /// Sets the processing chain of parameters. An error leaves the old chains working.
    pub fn set_chain(&self, parameters: &[Parameter], chain: Chain) -> Result<()> {
        self.shared.state()?.input.set_chain(parameters, chain)
    }

    /// The processing chain of a parameter.
    pub fn chain(&self, parameter: Parameter) -> Result<Chain> {
        Ok(self.shared.state()?.input.chain(parameter))
    }

    /// Sets the filter of found connections. It runs in the callback thread, the answer is
    /// remembered while the program is visible. Without a filter only this computer is allowed.
    pub fn set_connection_filter(
        &self,
        filter: impl Fn(&ConnectionRequest) -> Result<Decision> + Send + Sync + 'static,
    ) -> Result<()> {
        // The old one is freed after the lock: that can run code of the application, which waits for
        // the lock or for a thread that waits for it. The same in the next three methods.
        let old = self.shared.state()?.filter.replace(Arc::new(filter));
        drop(old);
        Ok(())
    }

    /// Removes the filter: only programs on this computer are allowed.
    pub fn clear_connection_filter(&self) -> Result<()> {
        let old = self.shared.state()?.filter.take();
        drop(old);
        Ok(())
    }

    /// Sets the callback that returns the settings for a new avatar. It runs in the callback
    /// thread, the face is not sent to the avatar until it answers, at most 2 s.
    pub fn set_avatar_configurator(
        &self,
        configurator: impl Fn(&AvatarRequest) -> Result<ConnectionConfig> + Send + Sync + 'static,
    ) -> Result<()> {
        let old = self.shared.state()?.configurator.replace(Arc::new(configurator));
        drop(old);
        Ok(())
    }

    /// Removes the avatar callback: a new avatar keeps the current settings.
    pub fn clear_avatar_configurator(&self) -> Result<()> {
        let old = self.shared.state()?.configurator.take();
        drop(old);
        Ok(())
    }

    /// Stops the discovery of a protocol. Open connections stay.
    pub fn stop_discovery(&self, protocol: ProtocolId) -> Result<()> {
        self.shared.stop_discovery(protocol)
    }

    /// Opens a connection of any protocol. The protocol crates have ready functions for theirs.
    pub fn add_connection(
        &self,
        setup: Setup,
        protocol: Box<dyn Protocol>,
    ) -> Result<ConnectionId> {
        self.shared.add(setup, protocol)
    }

    /// The open connections.
    pub fn connections(&self) -> Result<Vec<ConnectionInfo>> {
        self.shared.infos()
    }

    /// Outputs that the connection sends now.
    pub fn outputs(&self, connection: ConnectionId) -> Result<Vec<OutputId>> {
        self.shared.outputs(connection)
    }

    /// Replaces the settings of a connection. An error leaves the old ones: an output of another
    /// protocol, or a half of an output that has only one side.
    pub fn configure(&self, connection: ConnectionId, config: ConnectionConfig) -> Result<()> {
        self.shared.configure(connection, config)
    }

    /// The settings of a connection.
    pub fn config(&self, connection: ConnectionId) -> Result<ConnectionConfig> {
        self.shared.config(connection)
    }

    /// Moves one output through its whole range, the rest of the face is neutral. Works also for a
    /// disabled output or half, also if the application has written its address: after the test it is
    /// neutral. A new avatar stops the test.
    pub fn start_test(&self, connection: ConnectionId, output: OutputId) -> Result<()> {
        self.shared.start_test(connection, output)
    }

    /// Stops the test and continues with the face.
    pub fn stop_test(&self, connection: ConnectionId) -> Result<()> {
        self.shared.link(connection).map(|link| link.stop_test())
    }

    /// Closes a connection.
    pub fn disconnect(&self, connection: ConnectionId) -> Result<()> {
        self.shared.link(connection)?;
        self.shared.close(connection, "closed by the application");
        Ok(())
    }

    /// The counters of a connection.
    pub fn diagnostics(&self, connection: ConnectionId) -> Result<Diagnostics> {
        self.shared.link(connection).map(|link| link.diagnostics())
    }

    /// Takes up to `maximum` events from the queue, oldest first. Works after a shutdown too.
    pub fn poll_events(&self, maximum: usize) -> Vec<Event> {
        self.shared.poll_events(maximum)
    }

    /// Stops all threads and frees the ports, waits for them at most 1 s. Later calls give
    /// [`ErrorCode::Closed`]. Can be called twice and from a callback.
    pub fn shutdown(&self) {
        self.shared.shutdown();
    }
}

impl Drop for Router {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// The time must be close to the clock of the library, otherwise it is probably from another clock.
fn check_clock(time: Timestamp, now: Timestamp) -> Result<()> {
    const SECOND: i64 = 1_000_000_000;
    let ahead = time.as_nanos().saturating_sub(now.as_nanos());
    if (-60 * SECOND..=SECOND).contains(&ahead) {
        return Ok(());
    }
    let message = "the time is not from the monotonic clock of the library, use `now_ns()`";
    Err(Error::new(ErrorCode::InvalidTime, message))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_of_another_clock_is_rejected() {
        let now = 1_000_000_000_000;
        let check = |ahead: i64| {
            check_clock(Timestamp::from_nanos(now + ahead), Timestamp::from_nanos(now)).is_ok()
        };
        assert!(check(0) && check(1_000_000_000) && check(-60_000_000_000));
        assert!(!check(1_000_000_001) && !check(-60_000_000_001));
        assert!(!check(i64::MAX - now) && !check(-now));
    }

    #[test]
    fn frames_without_a_time_are_accepted_one_after_another() {
        let router = Router::new();
        let source = router.add_source(&[Parameter::JawOpen]).unwrap();
        for _ in 0..1000 {
            router.submit(source, &[0.5]).unwrap();
        }
        // UTC instead of the monotonic clock.
        let utc = Timestamp::from_nanos(1_800_000_000_000_000_000);
        assert_eq!(
            router.submit_at(source, utc, &[0.5]).unwrap_err().code(),
            ErrorCode::InvalidTime
        );
        router.shutdown();
        assert_eq!(router.submit(source, &[0.5]).unwrap_err().code(), ErrorCode::Closed);
    }
}
