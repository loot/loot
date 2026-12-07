use std::{ffi::c_char, sync::OnceLock};

use log::{Level, LevelFilter, Record};
use loot_rs::Error;

static LOGGER_HANDLE: OnceLock<CallbackLogger> = OnceLock::new();

pub(crate) type Callback = unsafe extern "C" fn(u8, *const c_char, usize);

pub(crate) struct CallbackLogger {
    callback: Box<Callback>,
}

impl CallbackLogger {
    pub(crate) fn new(callback: Callback) -> Self {
        Self {
            callback: Box::new(callback),
        }
    }

    fn filter_log(module_path: &str) -> bool {
        const ALLOWED_PREFIXES: &[&str] = &["loot_rs::", "loot_cxx::", "libloot::"];

        ALLOWED_PREFIXES.iter().any(|p| module_path.starts_with(p))
    }
}

impl log::Log for CallbackLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) && record.module_path().is_some_and(Self::filter_log) {
            // These numbers match the values of the levels defined by libloot's LogLevel.
            let cpp_level = match record.level() {
                Level::Trace => 0,
                Level::Debug => 1,
                Level::Info => 2,
                Level::Warn => 3,
                Level::Error => 4,
            };

            let message = format!("{}", record.args());

            // SAFETY: This is safe so long as callback remains a valid function pointer.
            unsafe { (self.callback)(cpp_level, message.as_ptr().cast(), message.len()) };
        }
    }

    fn flush(&self) {}
}

pub(crate) fn init_logger(logger: CallbackLogger) -> Result<(), Error> {
    log::set_logger(LOGGER_HANDLE.get_or_init(|| logger))?;

    Ok(())
}

pub(crate) fn set_log_level(enable_debug: bool) {
    let max_level = if enable_debug {
        LevelFilter::Trace
    } else {
        LevelFilter::Info
    };
    log::set_max_level(max_level);
}
