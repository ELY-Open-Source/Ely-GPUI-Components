//! Log lines that say what happened, never text a host supplied or a person typed.

use std::{
    fmt,
    hash::{DefaultHasher, Hash, Hasher},
    ops::Range,
    time::Duration,
};

use gpui::{Axis, Bounds, ElementId, EntityId, Pixels, Point, ResizeEdge, Size, WindowId};
use jiff::{
    Timestamp,
    civil::{Date, DateTime, Time},
};

/// A value a log line may carry: a number, a flag, a word written in Ely's source, a size, a duration, a date, an enum by [`logged_enum!`], or an element id as a hash; never a label, title, value, key, query, path or other text a host supplied or a person typed. An impl on any other type writes each field through its own `show`, never a derived `Debug`.
#[doc(hidden)]
pub trait Logged {
    /// Writes the value for `{}` (`display`) or `{:?}`.
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result;
}

/// Makes an enum `Logged` by its variants' names; every variant is listed, and one field, itself `Logged`, is named to be written too.
///
/// ```
/// enum Side { Left, Right }
/// ely_core::logged_enum!(Side { Left, Right });
/// ely_core::info!("dock: {:?}", Side::Left);
///
/// enum Turned { Plain, Heading(u8) }
/// ely_core::logged_enum!(Turned { Plain, Heading(level) });
/// ely_core::info!("block: {:?} or {:?}", Turned::Plain, Turned::Heading(2));
/// ```
///
/// A variant that carries a value, text perhaps, is refused:
///
/// ```compile_fail,E0532
/// enum Opened { Nothing, File(String) }
/// ely_core::logged_enum!(Opened { Nothing, File });
/// ```
///
/// Naming the field does not let text through:
///
/// ```compile_fail,E0277
/// enum Opened { Nothing, File(String) }
/// ely_core::logged_enum!(Opened { Nothing, File(path) });
/// ```
#[doc(hidden)]
#[macro_export]
macro_rules! logged_enum {
    ($ty:ty { $($variant:ident $(($field:ident))?),+ $(,)? }) => {
        impl $crate::primitives::Logged for $ty {
            fn show(
                &self,
                f: &mut ::std::fmt::Formatter<'_>,
                _display: bool,
            ) -> ::std::fmt::Result {
                match self {
                    $(Self::$variant $(($field))? => {
                        f.write_str(stringify!($variant))?;
                        $(
                            f.write_str("(")?;
                            $crate::primitives::Logged::show($field, f, _display)?;
                            f.write_str(")")?;
                        )?
                        Ok(())
                    })+
                }
            }
        }
    };
}

macro_rules! debugged {
    ($($ty:ty),* $(,)?) => {
        $(impl Logged for $ty {
            fn show(&self, f: &mut fmt::Formatter<'_>, _: bool) -> fmt::Result {
                fmt::Debug::fmt(self, f)
            }
        })*
    };
}

/// An element of a logged slice or `Vec`: a number or a size, never a byte or a character of text.
#[doc(hidden)]
pub trait Listed: Logged {}

macro_rules! displayed {
    ($($ty:ty),* $(,)?) => {
        $(impl Logged for $ty {
            fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
                if display {
                    fmt::Display::fmt(self, f)
                } else {
                    fmt::Debug::fmt(self, f)
                }
            }
        })*
    };
}

displayed!(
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
    Pixels,
    Date,
    Time,
    DateTime,
    Timestamp,
);

debugged!(
    EntityId,
    WindowId,
    Duration,
    Point<Pixels>,
    Size<Pixels>,
    Bounds<Pixels>,
    Axis,
    ResizeEdge,
);

impl Listed for usize {}
impl Listed for f32 {}
impl Listed for f64 {}
impl Listed for Pixels {}
impl Listed for Option<Pixels> {}

/// An element id may hold a host's name or path, so a line carries its hash.
impl Logged for ElementId {
    fn show(&self, f: &mut fmt::Formatter<'_>, _: bool) -> fmt::Result {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        write!(f, "#{:08x}", hasher.finish() as u32)
    }
}

impl<T: Logged + ?Sized> Logged for &T {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        (**self).show(f, display)
    }
}

impl<T: Logged> Logged for Option<T> {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        match self {
            Some(value) => {
                f.write_str("Some(")?;
                value.show(f, display)?;
                f.write_str(")")
            }
            None => f.write_str("None"),
        }
    }
}

impl<T: Logged> Logged for Range<T> {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        self.start.show(f, display)?;
        f.write_str("..")?;
        self.end.show(f, display)
    }
}

impl<T: Listed> Logged for [T] {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        f.write_str("[")?;
        for (ix, value) in self.iter().enumerate() {
            if ix > 0 {
                f.write_str(", ")?;
            }
            value.show(f, display)?;
        }
        f.write_str("]")
    }
}

impl<T: Listed> Logged for Vec<T> {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        self.as_slice().show(f, display)
    }
}

impl<A: Logged, B: Logged> Logged for (A, B) {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        f.write_str("(")?;
        self.0.show(f, display)?;
        f.write_str(", ")?;
        self.1.show(f, display)?;
        f.write_str(")")
    }
}

impl<A: Logged, B: Logged, C: Logged> Logged for (A, B, C) {
    fn show(&self, f: &mut fmt::Formatter<'_>, display: bool) -> fmt::Result {
        f.write_str("(")?;
        self.0.show(f, display)?;
        f.write_str(", ")?;
        self.1.show(f, display)?;
        f.write_str(", ")?;
        self.2.show(f, display)?;
        f.write_str(")")
    }
}

/// A [`Logged`] argument, written through its own [`Logged::show`].
#[doc(hidden)]
pub struct Shown<'a, T: Logged + ?Sized>(pub &'a T);

impl<T: Logged + ?Sized> fmt::Display for Shown<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.show(f, true)
    }
}

impl<T: Logged + ?Sized> fmt::Debug for Shown<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.show(f, false)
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

/// Writes one record under the call site's module, file and line, as `log`'s own macros do; only `logged_at!` calls it, and clippy refuses any other caller.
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
/// So are a string's bytes:
///
/// ```compile_fail,E0277
/// let label = String::from("Quarterly report");
/// ely_core::info!("list: opened {:?}", label.as_bytes());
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
            #[allow(clippy::disallowed_methods)]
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
    use std::sync::{Arc, Mutex};

    use gpui::ElementId;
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
        let named = ElementId::Name("Quarterly report.xlsx".into());
        let child = ElementId::NamedChild(Arc::new(named.clone()), "C:/Reports".into());
        crate::warn!(
            "logged ids: {:?} {} {:?}",
            named,
            Some(child.clone()),
            (child, 1usize)
        );
        let seen = SEEN.lock().expect("no test panics holding the log");
        let module = module_path!().to_string();
        assert!(
            seen.contains(&(module.clone(), Some(module), "logged test: 2 of 5".into())),
            "{seen:?}"
        );
        let ids = seen
            .iter()
            .find(|(_, _, line)| line.starts_with("logged ids: "))
            .expect("the id line is kept");
        assert!(
            !ids.2.contains("Quarterly") && !ids.2.contains("Reports"),
            "{ids:?}"
        );
        assert_eq!(ids.2.matches('#').count(), 3, "{ids:?}");
    }
}
