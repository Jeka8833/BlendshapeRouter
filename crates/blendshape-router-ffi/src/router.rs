use crate::connection::protocol;
use crate::error::{RouterError, guard, invalid};
use crate::types::{ChainMemory, core_chain, core_parameters};
use crate::*;
use blendshape_router_core as core;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

/// Question to the connection filter: may the library send data to this program?
#[data]
#[derive(Clone, Debug)]
pub struct ConnectionRequest {
    pub protocol: Protocol,
    /// Name in the network, or an empty string.
    pub name: String,
    /// `ip:port`.
    pub address: String,
    /// The program runs on this computer.
    pub this_computer: bool,
}

/// Answer of the connection filter.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Decision {
    /// Do not connect.
    Deny = 0,
    /// Connect.
    Allow = 1,
}

/// Decides about every program that discovery finds. Called from the callback thread.
#[export]
pub trait ConnectionFilter: Send + Sync {
    /// Called once per program while it is visible. An error or no answer in 2 s means `Deny`.
    fn on_connection(&self, request: ConnectionRequest) -> Result<Decision, String>;
}

pub(crate) fn socket(text: &str) -> Result<SocketAddr, RouterError> {
    text.parse().map_err(|_| invalid("an address must look like 127.0.0.1:9000"))
}

pub(crate) fn id(connection: u64) -> core::ConnectionId {
    core::ConnectionId::new(connection)
}

/// Takes frames, calculates the values for every connection and sends them.
///
/// All methods can be called from any thread and from the callbacks. No method waits for the
/// network, the solver or a callback; only `shutdown` waits for the threads, at most 1 s.
///
/// Call `shutdown` first and free the object (`Dispose`, `close`) only when no other thread uses it.
#[export]
pub struct Router {
    pub(crate) inner: core::Router,
    chains: ChainMemory,
}

#[export]
impl Router {
    /// Creates a router without connections.
    pub fn new() -> Self {
        crate::journal::start();
        Self { inner: core::Router::new(), chains: ChainMemory::default() }
    }

    // ----- frames

    /// Describes what one device or tracker gives and in which order. Returns its number.
    ///
    /// In a frame a number takes one value and a rotation takes four: x, y, z, w.
    pub fn add_source(&self, parameters: Vec<Parameter>) -> Result<u32, RouterError> {
        guard(|| Ok(self.inner.add_source(&core_parameters(&parameters)?)?.number()))
    }
    /// Gives a frame with the current time.
    pub fn submit(&self, source: u32, values: &[f32]) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.submit(core::SourceId::new(source), values)?))
    }
    /// Gives a frame with the time of capture on the monotonic clock, see `now_ns()`. The time must not
    /// go back, for all sources together.
    pub fn submit_at(&self, source: u32, time_ns: i64, values: &[f32]) -> Result<(), RouterError> {
        let time = core::Timestamp::from_nanos(time_ns);
        guard(|| Ok(self.inner.submit_at(core::SourceId::new(source), time, values)?))
    }
    /// Returns parameters to "no data": they are calculated from related ones or become 0.
    pub fn clear(&self, parameters: Vec<Parameter>) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear(&core_parameters(&parameters)?)?))
    }
    /// Returns all parameters to "no data".
    pub fn clear_all(&self) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear_all()?))
    }
    /// Sets the processing steps of parameters. An empty list removes them. An error leaves the old
    /// steps working.
    pub fn set_chain(
        &self,
        parameters: Vec<Parameter>,
        steps: Vec<Step>,
    ) -> Result<(), RouterError> {
        guard(|| {
            self.inner.set_chain(&core_parameters(&parameters)?, core_chain(&steps)?)?;
            self.chains.set(&parameters, &steps);
            Ok(())
        })
    }
    /// The processing steps of a parameter.
    pub fn chain(&self, parameter: Parameter) -> Result<Vec<Step>, RouterError> {
        guard(|| Ok(self.chains.get(parameter)))
    }

    // ----- callbacks and events

    /// Sets the filter of found connections. Without a filter only this computer is allowed.
    pub fn set_connection_filter(
        &self,
        filter: Arc<dyn ConnectionFilter>,
    ) -> Result<(), RouterError> {
        guard(|| {
            Ok(self.inner.set_connection_filter(move |r| {
                let request = ConnectionRequest {
                    protocol: protocol(r.protocol),
                    name: r.name.clone(),
                    address: r.address.to_string(),
                    this_computer: r.this_computer,
                };
                match filter.on_connection(request) {
                    Ok(Decision::Allow) => Ok(core::Decision::Allow),
                    Ok(Decision::Deny) => Ok(core::Decision::Deny),
                    Err(e) => Err(core::Error::new(core::ErrorCode::Callback, e)),
                }
            })?)
        })
    }
    /// Removes the filter: only programs on this computer are allowed.
    pub fn clear_connection_filter(&self) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear_connection_filter()?))
    }
    /// Takes up to `maximum` events from the queue, oldest first. Works after `shutdown` too.
    pub fn poll_events(&self, maximum: u32) -> Result<Vec<Event>, RouterError> {
        guard(|| {
            Ok(self.inner.poll_events(maximum as usize).into_iter().map(Event::from).collect())
        })
    }

    // ----- connections, the same for every protocol. The protocols add their own `connect_*` and
    // `discover_*` methods in vrchat.rs and general.rs.

    /// Stops the discovery of a protocol. Open connections stay.
    pub fn stop_discovery(&self, protocol: Protocol) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.stop_discovery(core::ProtocolId::new(protocol as i32))?))
    }
    /// The open connections.
    pub fn connections(&self) -> Result<Vec<ConnectionInfo>, RouterError> {
        guard(|| Ok(self.inner.connections()?.into_iter().map(ConnectionInfo::from).collect()))
    }
    /// Outputs that the connection sends now.
    pub fn outputs(&self, connection: u64) -> Result<Vec<Output>, RouterError> {
        guard(|| {
            let outputs = self.inner.outputs(id(connection))?;
            Ok(outputs.into_iter().filter_map(|o| Output::from_number(o.number())).collect())
        })
    }
    /// Replaces the settings of a connection.
    pub fn configure(&self, connection: u64, config: ConnectionConfig) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.configure(id(connection), config.to_core()?)?))
    }
    /// The settings of a connection.
    pub fn config(&self, connection: u64) -> Result<ConnectionConfig, RouterError> {
        guard(|| Ok(ConnectionConfig::from_core(&self.inner.config(id(connection))?)))
    }
    /// Moves one output through its whole range, the rest of the face is neutral.
    pub fn start_test(&self, connection: u64, output: Output) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.start_test(id(connection), core::OutputId::new(output as i32))?))
    }
    /// Stops the test and continues with the face.
    pub fn stop_test(&self, connection: u64) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.stop_test(id(connection))?))
    }
    /// The counters of a connection.
    pub fn diagnostics(&self, connection: u64) -> Result<Diagnostics, RouterError> {
        guard(|| {
            let d = self.inner.diagnostics(id(connection))?;
            Ok(Diagnostics {
                frames: d.frames,
                skipped_frames: d.skipped_frames,
                packets: d.packets,
                send_errors: d.send_errors,
                solver_failures: d.solver_failures,
            })
        })
    }
    /// Closes a connection.
    pub fn disconnect(&self, connection: u64) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.disconnect(id(connection))?))
    }
    /// Stops all threads and frees the ports. Later calls give the error `Closed`. Can be called
    /// twice and from a callback.
    pub fn shutdown(&self) -> Result<(), RouterError> {
        guard(|| {
            self.inner.shutdown();
            Ok(())
        })
    }
}

pub(crate) fn first_config(
    config: &Option<ConnectionConfig>,
) -> Result<core::ConnectionConfig, RouterError> {
    config.as_ref().map_or_else(|| Ok(core::ConnectionConfig::new()), ConnectionConfig::to_core)
}

pub(crate) fn period(ms: u32) -> Result<Duration, RouterError> {
    if ms == 0 {
        return Err(invalid("a period must be above 0 ms"));
    }
    Ok(Duration::from_millis(ms.into()))
}
