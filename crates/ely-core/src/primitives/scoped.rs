//! A value held in scope while a child lays out and prepaints, read as a context is.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, Global, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Window,
};

struct Scope<T>(Vec<T>);

impl<T: 'static> Global for Scope<T> {}

impl<T> Default for Scope<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

/// The value of the innermost `Scoped<T>` whose child lays out now.
pub(crate) fn current<T: Clone + 'static>(cx: &App) -> Option<T> {
    cx.try_global::<Scope<T>>()
        .and_then(|scope| scope.0.last().cloned())
}

fn scoped<T: Clone + 'static, R>(value: &T, cx: &mut App, f: impl FnOnce(&mut App) -> R) -> R {
    cx.default_global::<Scope<T>>().0.push(value.clone());
    let out = f(cx);
    cx.global_mut::<Scope<T>>().0.pop();
    out
}

/// Holds `value` in scope while `child` lays out and prepaints: gpui renders a child as its parent lays out, a cached view in prepaint.
pub(crate) struct Scoped<T> {
    value: T,
    child: AnyElement,
}

impl<T> Scoped<T> {
    pub(crate) fn new(value: T, child: AnyElement) -> Self {
        Self { value, child }
    }
}

impl<T: Clone + 'static> Element for Scoped<T> {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child = &mut self.child;
        let layout = scoped(&self.value, cx, |cx| child.request_layout(window, cx));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let child = &mut self.child;
        scoped(&self.value, cx, |cx| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
