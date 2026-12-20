use std::{cell::RefCell, rc::Rc};

use gpui::{App, IntoElement, Pixels, RenderOnce, TestAppContext, Window, div, px, size};

use crate::{
    shell::{SplashScreen, open_hosted},
    theme::{ActiveTheme as _, Theme},
};

/// Content that keeps the rem of every frame it draws.
#[derive(IntoElement, Clone)]
struct Probe(Rc<RefCell<Vec<Pixels>>>);

impl RenderOnce for Probe {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        self.0.borrow_mut().push(window.rem_size());
        div()
    }
}

/// A hosted window draws its first frame at the rem it was given, and its size grows with it (issue #75).
#[gpui::test]
async fn a_hosted_window_opens_at_its_rem(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let probe = Probe(seen.clone());
    let opening =
        cx.update(|cx| open_hosted("Hosted", size(px(400.0), px(300.0)), px(20.0), probe, cx));
    let handle = opening.await.expect("a window");
    assert_eq!(seen.borrow().first(), Some(&px(20.0)));
    let (rem, bounds) = handle
        .update(cx, |_, window, _| (window.rem_size(), window.bounds().size))
        .expect("an open window");
    assert_eq!(rem, px(20.0));
    assert_eq!(bounds, size(px(500.0), px(375.0)));
}

/// A splash screen opens at its rem, its size scaled the same way.
#[gpui::test]
async fn a_splash_opens_at_its_rem(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let base = cx.read(|cx| cx.theme().splash_window());
    let opening = cx.update(|cx| SplashScreen::new("Ely").open(px(24.0), cx));
    let handle = opening.await.expect("a window");
    let (rem, bounds) = handle
        .update(cx, |_, window, _| (window.rem_size(), window.bounds().size))
        .expect("an open window");
    assert_eq!(rem, px(24.0));
    assert_eq!(bounds, base.map(|side| side * 1.5));
}

/// A rem that is no positive size keeps the base rem and the size given.
#[gpui::test]
async fn a_bad_rem_keeps_the_base(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    for bad in [px(0.0), px(-4.0), px(f32::NAN)] {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let probe = Probe(seen.clone());
        let opening =
            cx.update(|cx| open_hosted("Hosted", size(px(400.0), px(300.0)), bad, probe, cx));
        let handle = opening.await.expect("a window");
        assert_eq!(seen.borrow().first(), Some(&px(16.0)), "{bad:?}");
        let bounds = handle
            .update(cx, |_, window, _| window.bounds().size)
            .expect("an open window");
        assert_eq!(bounds, size(px(400.0), px(300.0)), "{bad:?}");
    }
}

/// A scaled size past the display is held to it.
#[gpui::test]
async fn a_hosted_window_stays_on_the_display(cx: &mut TestAppContext) {
    cx.update(Theme::init);
    let probe = Probe(Rc::default());
    let opening =
        cx.update(|cx| open_hosted("Hosted", size(px(1600.0), px(900.0)), px(32.0), probe, cx));
    let handle = opening.await.expect("a window");
    let (bounds, display) = handle
        .update(cx, |_, window, cx| {
            let display = window.display(cx).expect("a display").visible_bounds().size;
            (window.bounds().size, display)
        })
        .expect("an open window");
    assert!(
        bounds.width <= display.width && bounds.height <= display.height,
        "{bounds:?} on {display:?}"
    );
}
