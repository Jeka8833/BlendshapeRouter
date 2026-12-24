use blendshape_router_core as core;
use boltffi::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Stable number of an error. New codes can appear.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ErrorCode {
    /// A value is wrong: not finite, out of range, wrong length and so on.
    InvalidArgument = 1,
    /// The time is older than the previous one, a parameter was already given for this time, or the
    /// time is not from the monotonic clock.
    InvalidTime = 2,
    /// The object is shut down.
    Closed = 3,
    /// There is no such source, connection or output.
    NotFound = 4,
    /// The operation does not fit this protocol or parameter.
    Unsupported = 5,
    /// The address, the type or the access does not match what the program reports.
    AddressMismatch = 6,
    /// The face data of this connection controls the address. Disable the output first.
    AddressInUse = 7,
    /// The queue is full.
    QueueFull = 8,
    /// Socket or network failure.
    Network = 9,
    /// A callback failed or did not answer in time.
    Callback = 10,
    /// A bug in the library.
    Internal = 99,
}

/// Error of the library. Rely on the code, the text can change.
#[error]
#[derive(Clone, Debug)]
pub struct RouterError {
    pub code: ErrorCode,
    pub message: String,
}

pub(crate) fn code(code: core::ErrorCode) -> ErrorCode {
    use core::ErrorCode as C;
    match code {
        C::InvalidArgument => ErrorCode::InvalidArgument,
        C::InvalidTime => ErrorCode::InvalidTime,
        C::Closed => ErrorCode::Closed,
        C::NotFound => ErrorCode::NotFound,
        C::Unsupported => ErrorCode::Unsupported,
        C::AddressMismatch => ErrorCode::AddressMismatch,
        C::AddressInUse => ErrorCode::AddressInUse,
        C::QueueFull => ErrorCode::QueueFull,
        C::Network => ErrorCode::Network,
        C::Callback => ErrorCode::Callback,
        _ => ErrorCode::Internal,
    }
}

impl From<core::Error> for RouterError {
    fn from(e: core::Error) -> Self {
        Self { code: code(e.code()), message: e.message().to_string() }
    }
}

pub(crate) fn invalid(message: &str) -> RouterError {
    RouterError { code: ErrorCode::InvalidArgument, message: message.into() }
}

/// A panic must not cross the border: BoltFFI would abort the whole process.
pub(crate) fn guard<T>(f: impl FnOnce() -> Result<T, RouterError>) -> Result<T, RouterError> {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        Err(RouterError { code: ErrorCode::Internal, message: format!("internal error: {text}") })
    })
}

/// The same for a future.
#[cfg(feature = "vrcft-network")]
pub(crate) async fn guard_async<T>(
    f: impl Future<Output = Result<T, RouterError>>,
) -> Result<T, RouterError> {
    let mut f = std::pin::pin!(f);
    std::future::poll_fn(move |cx| match guard(|| Ok(f.as_mut().poll(cx))) {
        Ok(poll) => poll,
        Err(e) => std::task::Poll::Ready(Err(e)),
    })
    .await
}
