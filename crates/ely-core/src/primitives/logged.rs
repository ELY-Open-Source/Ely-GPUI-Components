//! Log lines that say what happened, never text a host supplied or a person typed.

use std::{fmt, ops::Range, time::Duration};

use gpui::{Axis, Bounds, ElementId, EntityId, Pixels, Point, ResizeEdge, Size, WindowId};
use jiff::{
    Timestamp,
    civil::{Date, DateTime, Time},
};

/// A value a log line may carry: a number, a flag, a fixed word, an id, a size, a duration or a fieldless enum; never a label, title, value, query, path or other text a host supplied or a person typed.
#[doc(hidden)]
pub trait Logged {}

macro_rules! logged {
    ($($ty:ty),* $(,)?) => {
        $(impl Logged for $ty {})*
    };
}

logged!(
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    f32,
    f64,
    bool,
    &'static str,
    ElementId,
    EntityId,
    Duration,
    Pixels,
    Point<Pixels>,
    Size<Pixels>,
    Bounds<Pixels>,
    Date,
    Time,
    DateTime,
    Timestamp,
    Axis,
    ResizeEdge,
    WindowId,
);

impl<T: Logged + ?Sized> Logged for &T {}
impl<T: Logged> Logged for Option<T> {}
impl<T: Logged> Logged for Range<T> {}
impl<T: Logged> Logged for [T] {}
impl<T: Logged> Logged for Vec<T> {}
impl<A: Logged, B: Logged> Logged for (A, B) {}
impl<A: Logged, B: Logged, C: Logged> Logged for (A, B, C) {}

/// A [`Logged`] argument, written as its own `Display` or `Debug`.
#[doc(hidden)]
pub struct Shown<'a, T: Logged + ?Sized>(pub &'a T);

impl<T: Logged + fmt::Display + ?Sized> fmt::Display for Shown<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0, f)
    }
}

impl<T: Logged + fmt::Debug + ?Sized> fmt::Debug for Shown<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.0, f)
    }
}

/// The level of a line written by Ely's log macros.
#[doc(hidden)]
pub use log::Level as LogLevel;

/// Whether a line at `level` is written: the build's and the logger's maximum both allow it.
#[doc(hidden)]
pub fn log_enabled(level: LogLevel) -> bool {
    level <= log::STATIC_MAX_LEVEL && level <= log::max_level()
}

/// Writes one record under the call site's module, file and line, as `log`'s own macros do.
#[doc(hidden)]
pub fn emit(
    level: LogLevel,
    module: &'static str,
    file: &'static str,
    line: u32,
    args: fmt::Arguments<'_>,
) {
    log::logger().log(
        &log::Record::builder()
            .level(level)
            .target(module)
            .module_path_static(Some(module))
            .file_static(Some(file))
            .line(Some(line))
            .args(args)
            .build(),
    );
}

/// Writes a line at `$level` whose every argument is [`Logged`]; an inline capture such as `{label}` does not compile.
///
/// ```
/// let rows = 3usize;
/// ely_core::info!("list: {} rows", rows);
/// ```
///
/// Text a host or a person supplies is refused:
///
/// ```compile_fail,E0277
/// let label = String::from("Quarterly report");
/// ely_core::info!("list: opened {}", label);
/// ```
///
/// So is an inline capture, which would bypass the check:
///
/// ```compile_fail
/// let rows = 3usize;
/// ely_core::info!("list: {rows} rows");
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! logged_at {
    ($level:ident, $format:literal $(, $arg:expr)* $(,)?) => {{
        let level = $crate::primitives::LogLevel::$level;
        if $crate::primitives::log_enabled(level) {
            $crate::primitives::emit(
                level,
                module_path!(),
                file!(),
                line!(),
                format_args!(concat!($format) $(, $crate::primitives::Shown(&$arg))*),
            );
        }
    }};
}

/// Logs at `info` through [`logged_at`]: ids, indices, counts, lengths and enums, never a host's or a person's text.
#[doc(hidden)]
#[macro_export]
macro_rules! info {
    ($($rest:tt)+) => {
        $crate::logged_at!(Info, $($rest)+)
    };
}

/// Logs at `debug` through [`logged_at`].
#[doc(hidden)]
#[macro_export]
macro_rules! debug {
    ($($rest:tt)+) => {
        $crate::logged_at!(Debug, $($rest)+)
    };
}

/// Logs at `warn` through [`logged_at`].
#[doc(hidden)]
#[macro_export]
macro_rules! warn {
    ($($rest:tt)+) => {
        $crate::logged_at!(Warn, $($rest)+)
    };
}

/// Logs at `error` through [`logged_at`].
#[doc(hidden)]
#[macro_export]
macro_rules! error {
    ($($rest:tt)+) => {
        $crate::logged_at!(Error, $($rest)+)
    };
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use log::{Log, Metadata, Record};

    /// Records kept as target, module path and message.
    static SEEN: Mutex<Vec<(String, Option<String>, String)>> = Mutex::new(Vec::new());

    struct Keep;

    impl Log for Keep {
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            true
        }

        fn log(&self, record: &Record<'_>) {
            let line = (
                record.target().to_string(),
                record.module_path().map(str::to_string),
                record.args().to_string(),
            );
            SEEN.lock()
                .expect("no test panics holding the log")
                .push(line);
        }

        fn flush(&self) {}
    }

    #[test]
    fn a_record_names_the_call_sites_module_and_its_values() {
        log::set_logger(&Keep).expect("no other test sets a logger");
        log::set_max_level(log::LevelFilter::Trace);
        crate::warn!("logged test: {} of {}", 2usize, 5usize);
        let seen = SEEN.lock().expect("no test panics holding the log");
        let module = module_path!().to_string();
        assert!(
            seen.contains(&(module.clone(), Some(module), "logged test: 2 of 5".into())),
            "{seen:?}"
        );
    }
}
