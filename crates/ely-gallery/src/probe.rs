use std::collections::HashMap;

use ely_gpui_component::primitives::Measure;
use gpui::{
    AnyWindowHandle, App, Bounds, Div, Global, IntoElement, ParentElement, Pixels, Styled, Task,
    WindowHandle, div,
};

/// Window bounds of named demo elements, for scripted capture.
#[derive(Default)]
pub struct Probes(HashMap<&'static str, Bounds<Pixels>>);

impl Global for Probes {}

impl Probes {
    #[cfg(not(target_family = "wasm"))]
    pub fn get(key: &str, cx: &App) -> Option<Bounds<Pixels>> {
        cx.try_global::<Probes>()
            .and_then(|probes| probes.0.get(key).copied())
    }
}

/// Wraps `element`, sized to it, so scripts can find it by `key`.
pub fn probe(key: &'static str, element: impl IntoElement) -> Div {
    div().flex().child(
        Measure::new(key, move |bounds, _, cx| {
            cx.default_global::<Probes>().0.insert(key, bounds);
        })
        .child(element),
    )
}

/// Windows the demos opened, by key, for scripted capture.
#[derive(Default)]
pub struct Opened(HashMap<&'static str, AnyWindowHandle>);

impl Global for Opened {}

impl Opened {
    pub fn insert(key: &'static str, handle: AnyWindowHandle, cx: &mut App) {
        cx.default_global::<Opened>().0.insert(key, handle);
    }

    /// Records the window once it opens, or logs why it failed.
    pub fn insert_when_open<V: 'static>(
        key: &'static str,
        opening: Task<anyhow::Result<WindowHandle<V>>>,
        cx: &mut App,
    ) {
        cx.spawn(async move |cx| match opening.await {
            Ok(handle) => cx.update(|cx| Self::insert(key, handle.into(), cx)),
            Err(error) => log::error!("gallery: {key} window failed: {error:#}"),
        })
        .detach();
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn take(key: &str, cx: &mut App) -> Option<AnyWindowHandle> {
        cx.default_global::<Opened>().0.remove(key)
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn get(key: &str, cx: &App) -> Option<AnyWindowHandle> {
        cx.try_global::<Opened>()
            .and_then(|opened| opened.0.get(key).copied())
    }
}
