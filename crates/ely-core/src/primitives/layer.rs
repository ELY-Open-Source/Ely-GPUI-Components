use std::{cell::RefCell, panic::Location};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, Style, Window, size,
};

thread_local! {
    /// The priorities of the layers laying out or prepainting now, innermost last.
    static LAYERS: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

fn within() -> Option<usize> {
    LAYERS.with_borrow(|layers| layers.last().copied())
}

/// Runs `f` with `priority` on the stack of layers.
fn inside<R>(priority: usize, f: impl FnOnce() -> R) -> R {
    LAYERS.with_borrow_mut(|layers| layers.push(priority));
    let result = f();
    LAYERS.with_borrow_mut(|layers| layers.pop());
    result
}

/// Draws `child` over the page, last inside a raise.
pub fn raise(id: impl Into<ElementId>, child: impl IntoElement) -> Raised {
    Raised {
        id: id.into(),
        child: Some(child.into_any_element()),
        layer: None,
        priority: 0,
        drawn: 0,
        nested: false,
    }
}

/// An element drawn over the page; see [`raise`].
pub struct Raised {
    id: ElementId,
    child: Option<AnyElement>,
    layer: Option<AnyElement>,
    priority: usize,
    drawn: usize,
    nested: bool,
}

impl Raised {
    /// A higher priority draws later, over the lower.
    pub fn with_priority(mut self, priority: usize) -> Self {
        self.priority = priority;
        self
    }
}

impl Element for Raised {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let outer = within();
        self.nested = outer.is_some();
        // Inside a layer it stays over that layer.
        self.drawn = outer.map_or(self.priority, |outer| outer + self.priority);
        let child = self.child.take().expect("a raised element lays out once");
        let mut layer = Layer {
            child,
            priority: self.drawn,
        }
        .into_any_element();
        let layout = if self.nested {
            let style = Style {
                position: Position::Absolute,
                ..Style::default()
            };
            window.request_layout(style, [], cx)
        } else {
            layer.request_layout(window, cx)
        };
        self.layer = Some(layer);
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mut layer = self.layer.take().expect("a raised element prepaints once");
        if !self.nested {
            window.defer_draw(layer, window.element_offset(), self.drawn, None);
            return;
        }
        // Deferred here, it keeps this place in the focus tree.
        let viewport = window.viewport_size();
        let space = size(
            AvailableSpace::Definite(viewport.width),
            AvailableSpace::Definite(viewport.height),
        );
        window.with_element_namespace(self.id.clone(), |window| {
            layer.layout_as_root(space, window, cx);
            window.defer_draw(layer, bounds.origin, self.drawn, None);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// What a raised element draws; what is raised inside it draws over it.
struct Layer {
    child: AnyElement,
    priority: usize,
}

impl Element for Layer {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout = inside(self.priority, || self.child.request_layout(window, cx));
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
        inside(self.priority, || self.child.prepaint(window, cx));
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
