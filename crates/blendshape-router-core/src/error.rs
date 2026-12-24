use std::fmt;

/// Result of the library.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Stable number of an error. New codes can appear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    code: ErrorCode,
    message: String,
}

impl Error {
    /// Creates an error.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
    /// The stable code.
    pub fn code(&self) -> ErrorCode {
        self.code
    }
    /// The text for a human.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
