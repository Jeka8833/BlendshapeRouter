//! The log of the library: a queue that the application reads.
use crate::{LogLevel, LogRecord};
use std::collections::VecDeque;
use std::sync::{Mutex, Once, PoisonError};
use std::time::SystemTime;

/// The newest records stay.
const MAXIMUM_RECORDS: usize = 1024;

static RECORDS: Mutex<VecDeque<LogRecord>> = Mutex::new(VecDeque::new());

struct Journal;

impl log::Log for Journal {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        // Not the messages of foreign crates below a warning: they are about their own insides.
        metadata.target().starts_with("blendshape_router") || metadata.level() <= log::Level::Warn
    }
    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            log::Level::Error => LogLevel::Error,
            log::Level::Warn => LogLevel::Warning,
            log::Level::Info => LogLevel::Information,
            log::Level::Debug | log::Level::Trace => LogLevel::Debug,
        };
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
        let unix_time_ns = i64::try_from(now.as_nanos()).unwrap_or(i64::MAX);
        let message = format!("{}: {}", record.target(), record.args());
        let mut records = RECORDS.lock().unwrap_or_else(PoisonError::into_inner);
        if records.len() == MAXIMUM_RECORDS {
            records.pop_front();
        }
        records.push_back(LogRecord { unix_time_ns, level, message });
    }
    fn flush(&self) {}
}

/// Called when the first object is created and by the functions of the log.
pub(crate) fn start() {
    static START: Once = Once::new();
    START.call_once(|| {
        if log::set_logger(&Journal).is_ok() {
            log::set_max_level(log::LevelFilter::Warn);
        }
    });
}

pub(crate) fn set_level(level: LogLevel) {
    start();
    log::set_max_level(match level {
        LogLevel::Off => log::LevelFilter::Off,
        LogLevel::Error => log::LevelFilter::Error,
        LogLevel::Warning => log::LevelFilter::Warn,
        LogLevel::Information => log::LevelFilter::Info,
        LogLevel::Debug => log::LevelFilter::Debug,
    });
}

pub(crate) fn poll(maximum: usize) -> Vec<LogRecord> {
    start();
    let mut records = RECORDS.lock().unwrap_or_else(PoisonError::into_inner);
    let count = maximum.min(records.len());
    records.drain(..count).collect()
}

#[cfg(all(test, feature = "general"))]
mod tests {
    use crate::{BabbleOptions, LogLevel, Router, poll_log, set_log_level};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// The only test with the log in this crate: the log is one for the whole process.
    #[test]
    fn events_are_written_to_the_log() {
        let router = Router::new();
        let open = || {
            let id =
                router.connect_babble("127.0.0.1:9".into(), BabbleOptions::defaults()).unwrap();
            router.disconnect(id).unwrap();
        };
        open();
        assert!(poll_log(100).is_empty(), "the usual level is a warning");

        set_log_level(LogLevel::Information);
        open();
        let records = poll_log(100);
        assert!(records.len() >= 2 && records.iter().all(|r| r.level == LogLevel::Information));
        assert!(
            records[0].message.contains("Connected") && records[0].message.contains("127.0.0.1:9")
        );
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as i64;
        assert!(records.iter().all(|r| (0..5_000_000_000).contains(&(now - r.unix_time_ns))));
        assert!(poll_log(100).is_empty(), "a record is given once");

        // The newest stay when nobody reads.
        (0..700).for_each(|_| open());
        assert_eq!(poll_log(10).len(), 10);
        assert_eq!(poll_log(u32::MAX).len(), 1024 - 10);

        set_log_level(LogLevel::Off);
        open();
        assert!(poll_log(100).is_empty());
    }
}
