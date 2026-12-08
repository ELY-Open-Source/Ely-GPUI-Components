//! The name a `FormField` gives the control laid out inside it, read as a context is.

use gpui::{App, SharedString};

use crate::primitives::{Scoped, scoped};

/// A field's label, and the line under it: its error, else its description.
#[derive(Clone, PartialEq, Default)]
pub(crate) struct Naming {
    pub(crate) name: SharedString,
    pub(crate) note: Option<SharedString>,
}

/// The naming of the innermost field whose control lays out now.
pub(crate) fn current(cx: &App) -> Option<Naming> {
    scoped::current(cx)
}

/// Holds a naming in scope while its control lays out and prepaints.
pub(crate) type Named = Scoped<Naming>;
