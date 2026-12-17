use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{Hsla, Rgba, hsla};

use crate::theme::{Palette, contrast, over};

/// The least contrast a resting thumb keeps with what lies beneath, WCAG's 3:1 for UI parts.
pub(super) const IDLE: f32 = 3.0;
/// The least contrast a hovered or dragged thumb keeps.
pub(super) const BUSY: f32 = 4.5;

static SPLIT_LOGGED: AtomicBool = AtomicBool::new(false);

/// The thumb's resting and busy fills over `surface`, or over every fill of `palette` a scroll box sits on.
pub(super) fn thumb_fills(palette: &Palette, surface: Option<Hsla>) -> (Hsla, Hsla) {
    let mut grounds = match surface {
        Some(surface) => vec![opaque(surface)],
        None => vec![palette.bg, palette.surface, palette.sunken, palette.overlay],
    };
    let mut ink = ink_for(palette.fg, &grounds);
    if grounds.iter().any(|ground| shown(ink, *ground) < BUSY) {
        if !SPLIT_LOGGED.swap(true, Ordering::Relaxed) {
            crate::error!(
                "scrollbar: the palette's fills take no one thumb; it reads on the ground, and `over` names another surface"
            );
        }
        grounds = vec![opaque(palette.bg)];
        ink = ink_for(palette.fg, &grounds);
    }
    let fill = |target| Hsla {
        a: grounds
            .iter()
            .map(|ground| alpha(ink, *ground, target))
            .fold(0.0, f32::max),
        ..ink
    };
    (fill(IDLE), fill(BUSY))
}

fn opaque(color: Hsla) -> Hsla {
    Hsla { a: 1.0, ..color }
}

/// The least contrast `fill` keeps over `ground` in an 8-bit target, which may store each channel of the ground and of the blend a step either way (D3D11 allows 0.6 of a step).
pub(super) fn shown(fill: Hsla, ground: Hsla) -> f32 {
    let byte = |channel: f32, up: bool| {
        let step = channel * 255.0;
        (if up { step.ceil() } else { step.floor() }) / 255.0
    };
    let ground = Rgba::from(opaque(ground));
    let mut least = f32::INFINITY;
    for way in 0..8u8 {
        let stored = Rgba {
            r: byte(ground.r, way & 1 != 0),
            g: byte(ground.g, way & 2 != 0),
            b: byte(ground.b, way & 4 != 0),
            a: 1.0,
        };
        let mixed = Rgba::from(over(fill, stored.into()));
        // Luminance rises with each channel, so over one stored ground the worst blend rounds every channel one way.
        for up in [false, true] {
            let drawn = Rgba {
                r: byte(mixed.r, up),
                g: byte(mixed.g, up),
                b: byte(mixed.b, up),
                a: 1.0,
            };
            least = least.min(contrast(drawn.into(), stored.into()));
        }
    }
    least
}

/// The theme's text where it reads on every ground, else black or white, whichever stands out more.
fn ink_for(fg: Hsla, grounds: &[Hsla]) -> Hsla {
    let fg = opaque(fg);
    if grounds.iter().all(|ground| shown(fg, *ground) >= BUSY) {
        return fg;
    }
    let (black, white) = (hsla(0.0, 0.0, 0.0, 1.0), hsla(0.0, 0.0, 1.0, 1.0));
    let weakest = |ink: Hsla| {
        grounds
            .iter()
            .map(|ground| shown(ink, *ground))
            .fold(f32::INFINITY, f32::min)
    };
    if weakest(black) >= weakest(white) {
        black
    } else {
        white
    }
}

/// A low 8-bit alpha at which `ink` over `ground` reaches `target`; 1 where none does.
fn alpha(ink: Hsla, ground: Hsla, target: f32) -> f32 {
    let reaches = |step: u8| {
        shown(
            Hsla {
                a: f32::from(step) / 255.0,
                ..ink
            },
            ground,
        ) >= target
    };
    if !reaches(255) {
        return 1.0;
    }
    let (mut low, mut high) = (0u8, 255u8);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if reaches(mid) {
            high = mid;
        } else {
            low = mid;
        }
    }
    f32::from(if reaches(low) { low } else { high }) / 255.0
}

#[cfg(test)]
mod tests {
    use gpui::{Hsla, Rgba, hsla};

    use super::{BUSY, IDLE, thumb_fills};
    use crate::theme::{Palette, contrast};

    /// The least contrast an 8-bit target may show, apart from the code under test: each channel of the ground, then of the blend, stored as any byte within 0.6 of a step, as D3D11 allows.
    fn shown(fill: Hsla, ground: Hsla) -> f32 {
        let bytes = |channel: f32| -> Vec<f32> {
            let step = channel * 255.0;
            (0..=255)
                .map(|byte| byte as f32)
                .filter(|byte| (byte - step).abs() <= 0.6)
                .map(|byte| byte / 255.0)
                .collect()
        };
        let colors = |color: Rgba| -> Vec<Rgba> {
            let mut all = Vec::new();
            for r in bytes(color.r) {
                for g in bytes(color.g) {
                    for b in bytes(color.b) {
                        all.push(Rgba { r, g, b, a: 1.0 });
                    }
                }
            }
            all
        };
        let top = Rgba::from(fill);
        let mut least = f32::INFINITY;
        for under in colors(Rgba::from(ground)) {
            let mix = |front: f32, back: f32| front * top.a + back * (1.0 - top.a);
            let blend = Rgba {
                r: mix(top.r, under.r),
                g: mix(top.g, under.g),
                b: mix(top.b, under.b),
                a: 1.0,
            };
            for drawn in colors(blend) {
                least = least.min(contrast(drawn.into(), under.into()));
            }
        }
        least
    }

    fn palettes() -> [(&'static str, Palette); 4] {
        [
            ("light", Palette::light(false)),
            ("light high contrast", Palette::light(true)),
            ("dark", Palette::dark(false)),
            ("dark high contrast", Palette::dark(true)),
        ]
    }

    #[test]
    fn the_thumb_reads_on_every_fill_of_each_theme() {
        for (name, palette) in palettes() {
            let (idle, busy) = thumb_fills(&palette, None);
            for ground in [palette.bg, palette.surface, palette.sunken, palette.overlay] {
                let (rest, hover) = (shown(idle, ground), shown(busy, ground));
                assert!(rest >= IDLE, "{name}: {rest} at rest over {ground:?}");
                assert!(hover >= BUSY, "{name}: {hover} busy over {ground:?}");
                assert!(hover > rest, "{name}: busy {hover} not above rest {rest}");
            }
        }
    }

    #[test]
    fn the_thumb_reads_on_a_page_the_theme_did_not_paint() {
        let (white, black) = (hsla(0.0, 0.0, 1.0, 1.0), hsla(0.0, 0.0, 0.0, 1.0));
        let grey = gpui::rgb(0x777777).into();
        for (name, palette) in palettes() {
            for ground in [white, black, grey] {
                let (idle, busy) = thumb_fills(&palette, Some(ground));
                let (rest, hover) = (shown(idle, ground), shown(busy, ground));
                assert!(rest >= IDLE, "{name}: {rest} at rest over {ground:?}");
                assert!(hover >= BUSY, "{name}: {hover} busy over {ground:?}");
            }
        }
    }

    #[test]
    fn the_thumb_reads_on_any_grey_page_stored_in_eight_bits() {
        for (name, palette) in palettes() {
            for step in 0..=1000 {
                let ground = hsla(0.0, 0.0, step as f32 / 1000.0, 1.0);
                let (idle, busy) = thumb_fills(&palette, Some(ground));
                let (rest, hover) = (shown(idle, ground), shown(busy, ground));
                assert!(rest >= IDLE, "{name}: {rest} at rest over {ground:?}");
                assert!(hover >= BUSY, "{name}: {hover} busy over {ground:?}");
            }
        }
    }

    #[test]
    fn the_thumb_reads_on_any_colored_page_stored_in_eight_bits() {
        let mut seed = 0x2545_f491_u32;
        let mut next = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed % 2560) as f32 / 2559.0
        };
        let mut grounds: Vec<Hsla> = (0..2000)
            .map(|_| {
                Rgba {
                    r: next(),
                    g: next(),
                    b: next(),
                    a: 1.0,
                }
                .into()
            })
            .collect();
        grounds.push(
            Rgba {
                r: 136.45 / 255.0,
                g: 12.1 / 255.0,
                b: 23.8 / 255.0,
                a: 1.0,
            }
            .into(),
        );
        grounds.push(
            Rgba {
                r: 136.9 / 255.0,
                g: 12.1 / 255.0,
                b: 23.8 / 255.0,
                a: 1.0,
            }
            .into(),
        );
        for (name, palette) in palettes() {
            for ground in &grounds {
                let (idle, busy) = thumb_fills(&palette, Some(*ground));
                let (rest, hover) = (shown(idle, *ground), shown(busy, *ground));
                assert!(rest >= IDLE, "{name}: {rest} at rest over {ground:?}");
                assert!(hover >= BUSY, "{name}: {hover} busy over {ground:?}");
            }
        }
    }

    #[test]
    fn a_palette_whose_one_fill_takes_no_busy_thumb_reads_on_its_ground() {
        let mut palette = Palette::light(false);
        let white = hsla(0.0, 0.0, 1.0, 1.0);
        (palette.bg, palette.sunken, palette.overlay) = (white, white, white);
        palette.surface = gpui::rgb(0x666666).into();
        let (idle, busy) = thumb_fills(&palette, None);
        assert!(shown(idle, white) >= IDLE);
        assert!(shown(busy, white) >= BUSY);
        assert_eq!(
            (idle, busy),
            thumb_fills(&palette, Some(white)),
            "drawn for the ground alone"
        );
    }

    #[test]
    fn a_palette_split_light_and_dark_reads_on_its_ground() {
        let mut palette = Palette::light(false);
        palette.bg = hsla(0.0, 0.0, 1.0, 1.0);
        palette.surface = hsla(0.0, 0.0, 0.0, 1.0);
        let (idle, busy) = thumb_fills(&palette, None);
        assert!(shown(idle, palette.bg) >= IDLE);
        assert!(shown(busy, palette.bg) >= BUSY);
        assert_eq!(
            (idle, busy),
            thumb_fills(&palette, Some(palette.bg)),
            "drawn for the ground alone"
        );
        let (over_black, _) = thumb_fills(&palette, Some(palette.surface));
        assert!(shown(over_black, palette.surface) >= IDLE);
    }

    #[test]
    fn a_translucent_surface_counts_as_opaque() {
        let palette = Palette::dark(false);
        let page = hsla(0.0, 0.0, 1.0, 0.5);
        assert_eq!(
            thumb_fills(&palette, Some(page)),
            thumb_fills(&palette, Some(hsla(0.0, 0.0, 1.0, 1.0)))
        );
    }
}
