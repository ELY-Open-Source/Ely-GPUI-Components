//! Inline formulas typeset among a paragraph's words.

use std::{cell::RefCell, ops::Range, rc::Rc, sync::Arc};

use gpui::{
    AnyElement, App, Bounds, Corners, Element, ElementId, GlobalElementId, HighlightStyle,
    InspectorElementId, LayoutId, Pixels, Point, RenderImage, SharedString, Size, TextLayout,
    TextStyleRefinement, Window, point,
};

use super::{OnLink, Over, drawn_text};
use crate::{
    MathError,
    math::atoms,
    theme::ActiveTheme,
    {
        tree::{Inline, Style},
        typeset,
    },
};

/// Glue that reserves a formula's width; a run wider than its line breaks inside.
const GLUE: char = '\u{00A0}';

/// Where a line may break between a formula's pieces.
const BREAK: char = '\u{200B}';

/// Relations TeX breaks inline math after, as commands.
const RELATIONS: &str = "le leq ge geq ne neq lt gt approx approxeq equiv sim simeq cong propto to gets \
    rightarrow Rightarrow leftarrow Leftarrow leftrightarrow Leftrightarrow \
    longrightarrow Longrightarrow iff implies impliedby mapsto in notin ni subset \
    subseteq supset supseteq ll gg leqslant geqslant coloneqq doteq asymp prec succ \
    preceq succeq models vdash dashv parallel perp mid";

/// Commands after which a sign is unary: operators, functions, openers.
const LEADING: &str = "pm mp times cdot div ast star circ bullet cap cup wedge vee land lor \
    setminus oplus ominus otimes oslash odot sum prod coprod int iint iiint oint bigcup \
    bigcap bigoplus bigotimes bigvee bigwedge lim liminf limsup max min sup inf det gcd \
    Pr arg sin cos tan cot sec csc sinh cosh tanh coth arcsin arccos arctan log ln lg \
    exp deg dim hom ker not neg lnot langle lfloor lceil lvert lVert vert Vert";

/// Spacing commands, read as white space.
const SPACES: &str = ", ; : ! quad qquad enspace thinspace medspace thickspace";

/// Commands reaching past a top-level break: infix fractions, switches, definitions.
const SPANNING: &str = "over atop choose above brace brack displaystyle textstyle scriptstyle \
    scriptscriptstyle color rm bf it sf tt cal frak mit em sl bfseries itshape \
    rmfamily mdseries upshape normalfont tiny scriptsize footnotesize small \
    normalsize large Large LARGE huge Huge def gdef edef xdef let global newcommand \
    renewcommand providecommand";

/// A typeset picture, its size, and the drawn span it covers.
type Picture = (Arc<RenderImage>, Size<Pixels>, Range<usize>);

/// Pieces of a formula's source, each typeset.
type Pieces = Result<Vec<(Range<usize>, Arc<RenderImage>, Size<Pixels>)>, MathError>;

/// An original span and the drawn span standing for it.
type Swap = (Range<usize>, Range<usize>);

/// The drawn text and how its bytes map back.
struct Shown {
    layout: TextLayout,
    swaps: Vec<Swap>,
    pictures: Vec<Picture>,
    /// One glue character's width.
    glue: Pixels,
}

/// Paragraph text whose formulas draw typeset over reserved glue.
pub(super) struct MathText {
    id: ElementId,
    inline: Inline,
    links: Option<ElementId>,
    on_link: Option<OnLink>,
    /// Washes over the original text.
    found: Over,
    shown: Rc<RefCell<Option<Shown>>>,
    text: Option<AnyElement>,
}

impl MathText {
    /// The element and how a point finds its original byte.
    pub(super) fn new(
        id: ElementId,
        inline: Inline,
        (links, on_link): (Option<ElementId>, Option<OnLink>),
        found: Over,
    ) -> (Self, impl Fn(Point<Pixels>) -> (usize, usize) + 'static) {
        let shown = Rc::new(RefCell::new(None));
        let read = shown.clone();
        let at = move |position| match &*read.borrow() {
            Some(Shown { layout, swaps, .. }) => {
                let (Ok(under) | Err(under)) = layout.index_for_position(position);
                let caret = super::point::nearest(layout, position);
                (back(swaps, caret), back(swaps, under))
            }
            None => (0, 0),
        };
        let text = Self {
            id,
            inline,
            links,
            on_link,
            found,
            shown,
            text: None,
        };
        (text, at)
    }
}

/// Where original byte `at` is drawn.
fn forward(swaps: &[Swap], at: usize) -> usize {
    let mut shift = 0isize;
    for (written, drawn) in swaps {
        if at < written.start {
            break;
        }
        if at < written.end {
            return drawn.start;
        }
        shift = drawn.end as isize - written.end as isize;
    }
    (at as isize + shift) as usize
}

/// The original byte drawn byte `at` stands for.
fn back(swaps: &[Swap], at: usize) -> usize {
    let mut shift = 0isize;
    for (written, drawn) in swaps {
        if at < drawn.start {
            break;
        }
        if at < drawn.end {
            return written.start;
        }
        shift = written.end as isize - drawn.end as isize;
    }
    (at as isize + shift) as usize
}

/// `source` cut where TeX breaks inline math: after a top-level relation or binary sign.
/// Whole when the pieces would not read as `source` does.
fn pieces(source: &str) -> Vec<Range<usize>> {
    let cuts = cuts(source);
    let ends = cuts.iter().copied().chain([source.len()]);
    let cut: Vec<Range<usize>> = std::iter::once(0)
        .chain(cuts.iter().copied())
        .zip(ends)
        .map(|(start, end)| start..end)
        .collect();
    if cut.len() == 1 || rejoins(source, &cut).unwrap_or(false) {
        return cut;
    }
    std::iter::once(0..source.len()).collect()
}

/// An empty atom, which keeps the space after a piece's last relation or sign.
const END: &str = r"\mathord{}";

/// The TeX that typesets each piece of `source`: all but the last closed by `END`.
fn ended<'a>(source: &'a str, cut: &'a [Range<usize>]) -> impl Iterator<Item = String> + 'a {
    cut.iter().enumerate().map(|(at, piece)| {
        let end = if at + 1 < cut.len() { END } else { "" };
        format!("{}{end}", &source[piece.clone()])
    })
}

/// Whether the pieces' atoms, one after another, are `source`'s own, set in one row.
fn rejoins(source: &str, cut: &[Range<usize>]) -> Result<bool, MathError> {
    let whole = atoms(source)?;
    if whole.iter().any(|atom| atom["type"] == "cr") {
        return Ok(false);
    }
    let end = atoms(END)?;
    let mut joined = Vec::new();
    for (at, tex) in ended(source, cut).enumerate() {
        joined.extend(atoms(&tex)?);
        // An `END` read into the piece's last command is not the last atom.
        if at + 1 < cut.len() && joined.pop().as_ref() != end.first() {
            return Ok(false);
        }
    }
    Ok(joined == whole)
}

/// Where `source` may break, none when a command or brace reaches across.
fn cuts(source: &str) -> Vec<usize> {
    let (mut depth, mut nested) = (0usize, 0usize);
    // Whether a token is a script or delimiter, and whether the last cut a relation.
    let (mut bound, mut related) = (false, false);
    // Whether the last token ends an operand, so a sign after it is binary.
    let mut operand = false;
    // Whether a cut waits for the scripts on its relation or sign.
    let mut pending = false;
    let mut cuts = Vec::new();
    let mut chars = source.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if c == '\\' && chars.next_if(|(_, c)| c.is_ascii_alphabetic()).is_some() {
            while chars.next_if(|(_, c)| c.is_ascii_alphabetic()).is_some() {}
        } else if c == '\\' {
            chars.next();
        }
        let end = chars.peek().map_or(source.len(), |(ix, _)| *ix);
        let token = &source[at..end];
        let spacing = (token.strip_prefix('\\'))
            .is_some_and(|word| word.trim().is_empty() || SPACES.split(' ').any(|one| one == word));
        if token.trim().is_empty() || spacing || token == "~" {
            continue;
        }
        let held = std::mem::take(&mut bound);
        let top = depth == 0 && nested == 0;
        let word = token.strip_prefix('\\').filter(|word| word.len() > 1);
        match token {
            "{" => depth += 1,
            "}" | r"\right" | r"\end" => {
                let open = if token == "}" {
                    &mut depth
                } else {
                    &mut nested
                };
                let Some(less) = open.checked_sub(1) else {
                    return Vec::new();
                };
                *open = less;
                bound = token == r"\right";
            }
            "%" => return Vec::new(),
            "^" | "_" | r"\middle" => bound = true,
            r"\left" | r"\begin" => {
                nested += 1;
                bound = token == r"\left";
            }
            _ if word.is_some_and(|word| SPANNING.split(' ').any(|one| one == word)) && top => {
                return Vec::new();
            }
            _ => {
                let size = token.trim_end_matches(['l', 'r', 'm']);
                bound = matches!(size, r"\big" | r"\Big" | r"\bigg" | r"\Bigg");
            }
        }
        let command = token
            .strip_prefix('\\')
            .is_some_and(|word| word.starts_with(|c: char| c.is_ascii_alphabetic()));
        // A command's arguments are unknown here, so a script of one keeps no cut.
        if pending && held && command {
            pending = false;
        }
        if pending
            && depth == 0
            && nested == 0
            && !matches!(token, "^" | "_")
            && !scripted(&source[end..])
        {
            pending = false;
            if !source[end..].trim().is_empty() {
                cuts.push(end);
            }
        }
        let relation = matches!(token, "=" | "<" | ">")
            || word.is_some_and(|word| RELATIONS.split(' ').any(|one| one == word));
        let opens = matches!(token, r"\{" | r"\|" | r"\left" | r"\middle" | r"\begin")
            || token.len() == 1 && "+-*/,;:([{^_&|".contains(token)
            || word.is_some_and(|word| LEADING.split(' ').any(|one| one == word));
        let follows = std::mem::replace(&mut operand, !relation && !opens && !bound);
        let sign = matches!(token, "+" | "-") && follows;
        if !top || held || !(relation || sign) {
            related = false;
            continue;
        }
        if related && relation {
            cuts.pop();
        }
        related = relation;
        if scripted(&source[end..]) {
            pending = true;
        } else if !source[end..].trim().is_empty() {
            cuts.push(end);
        }
    }
    cuts
}

/// Whether `c` is a superscript, subscript or prime TeX reads as a script.
fn unicode_script(c: char) -> bool {
    ratex_parser::unicode_sup_sub::unicode_sub_sup(c).is_some()
        || matches!(c, '\u{2032}'..='\u{2037}')
}

/// Whether `rest` opens with a script on the atom before it.
fn scripted(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.starts_with(['^', '_', '\''])
        || rest.starts_with(unicode_script)
        || [r"\limits", r"\nolimits"].iter().any(|word| {
            rest.strip_prefix(word)
                .is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_alphabetic()))
        })
}

/// Formula `ix` typeset in its pieces, or whole when a piece fails; None while one loads.
fn typeset_pieces(
    id: &ElementId,
    (ix, source): (usize, &str),
    font: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> Option<Pieces> {
    let set = |key: String, tex: String, window: &mut Window, cx: &mut App| {
        let key = (id.clone(), SharedString::from(key));
        typeset(key, (&SharedString::from(tex), false), font, window, cx)
    };
    let kept = window.use_keyed_state((id.clone(), format!("cut-{ix}")), cx, |_, _| {
        (source.to_string(), pieces(source))
    });
    if kept.read(cx).0 != source {
        let cut = pieces(source);
        kept.update(cx, |kept, _| *kept = (source.to_string(), cut));
    }
    let cut = kept.read(cx).1.clone();
    if cut.len() > 1 {
        let mut parts = Vec::new();
        for (at, tex) in ended(source, &cut).enumerate() {
            parts.push(set(format!("formula-{ix}-{at}"), tex, window, cx));
        }
        if parts.iter().all(|part| matches!(part, Some(Ok(_)))) {
            let laid = (cut.into_iter().zip(parts.into_iter().flatten().flatten()))
                .map(|(piece, (image, size))| (piece, image, size))
                .collect();
            return Some(Ok(laid));
        }
        if !parts.iter().any(|part| matches!(part, Some(Err(_)))) {
            return None;
        }
    }
    let whole = set(format!("formula-{ix}"), source.to_string(), window, cx)?;
    Some(whole.map(|(image, size)| vec![(0..source.len(), image, size)]))
}

/// `inline` with each swapped span drawn as `drawn_as[ix]`.
fn shown(inline: &Inline, swaps: &mut [Swap], drawn_as: &[String]) -> Inline {
    let mut text = String::new();
    let mut from = 0;
    for ((written, drawn), with) in swaps.iter_mut().zip(drawn_as) {
        text.push_str(&inline.text[from..written.start]);
        let start = text.len();
        text.push_str(with);
        *drawn = start..text.len();
        from = written.end;
    }
    text.push_str(&inline.text[from..]);
    let span = |range: &Range<usize>| forward(swaps, range.start)..forward(swaps, range.end);
    Inline {
        text,
        styles: (inline.styles.iter())
            .map(|(range, style)| (span(range), *style))
            .collect(),
        links: (inline.links.iter())
            .map(|(range, url)| (span(range), url.clone()))
            .collect(),
        sources: Vec::new(),
    }
}

impl Element for MathText {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        let style = window.text_style();
        let rem = window.rem_size();
        let font = style.font_size.to_pixels(rem);
        let glue = String::from(GLUE);
        let run = style.to_run(glue.len());
        let width = window
            .text_system()
            .shape_line(glue.into(), font, &[run], None)
            .width;
        let mut maths: Vec<Range<usize>> = (self.inline.styles.iter())
            .filter(|(_, style)| *style == Style::Math)
            .map(|(range, _)| range.clone())
            .collect();
        maths.sort_by_key(|range| range.start);
        let (mut swaps, mut drawn_as) = (Vec::new(), Vec::new());
        let (mut pictures, mut errors, mut whole) = (Vec::new(), Vec::new(), Vec::new());
        for (ix, range) in maths.into_iter().enumerate() {
            let source = &self.inline.text[range.clone()];
            match typeset_pieces(&self.id, (ix, source), font, window, cx) {
                Some(Ok(parts)) => {
                    for (at, (piece, image, size)) in parts.into_iter().enumerate() {
                        let piece = range.start + piece.start..range.start + piece.end;
                        if at > 0 {
                            drawn_as.push(BREAK.to_string());
                            swaps.push((piece.start..piece.start, 0..0));
                        }
                        let count = (size.width / width).ceil().max(1.0) as usize;
                        drawn_as.push(GLUE.to_string().repeat(count));
                        pictures.push((image, size, swaps.len()));
                        swaps.push((piece, 0..0));
                    }
                    whole.push(range);
                }
                // The formula is the user's text: not logged.
                Some(Err(error)) => {
                    crate::warn!("markdown: an inline formula shows as TeX, unset");
                    drawn_as.push(format!(" ({error})"));
                    errors.push(swaps.len());
                    swaps.push((range.end..range.end, 0..0));
                }
                None => {}
            }
        }
        let inline = shown(&self.inline, &mut swaps, &drawn_as);
        let moved = |range: &Range<usize>| forward(&swaps, range.start)..forward(&swaps, range.end);
        let hidden: Vec<Range<usize>> = whole.iter().map(moved).collect();
        let danger = HighlightStyle {
            color: Some(cx.theme().colors.danger),
            ..HighlightStyle::default()
        };
        let said = (errors.iter())
            .map(|ix| (swaps[*ix].1.clone(), danger))
            .chain((self.found.iter()).map(|(range, wash)| (moved(range), *wash)))
            .collect();
        let (mut text, layout) = drawn_text(
            &inline,
            (&hidden, said),
            self.links.clone(),
            &self.on_link,
            cx,
        );
        let tallest = pictures
            .iter()
            .map(|(_, size, _)| size.height)
            .fold(Pixels::ZERO, Pixels::max);
        // A tall formula opens the paragraph's lines.
        let taller = (tallest > style.line_height_in_pixels(rem)).then(|| TextStyleRefinement {
            line_height: Some(tallest.into()),
            ..TextStyleRefinement::default()
        });
        let id = window.with_text_style(taller, |window| text.request_layout(window, cx));
        let pictures = (pictures.into_iter())
            .map(|(image, size, ix)| (image, size, swaps[ix].1.clone()))
            .collect();
        *self.shown.borrow_mut() = Some(Shown {
            layout,
            swaps,
            pictures,
            glue: width,
        });
        self.text = Some(text);
        (id, ())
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
        if let Some(text) = &mut self.text {
            text.prepaint(window, cx);
        }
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
        let Some(text) = &mut self.text else {
            return;
        };
        text.paint(window, cx);
        let shown = self.shown.borrow();
        let Some(Shown {
            layout,
            pictures,
            glue,
            ..
        }) = &*shown
        else {
            return;
        };
        for (image, size, drawn) in pictures {
            let Some(bounds) = drawn_at(layout, drawn, *glue, *size) else {
                continue;
            };
            if window
                .paint_image(bounds, bounds, Corners::default(), image.clone(), 0, false)
                .is_err()
            {
                crate::error!("markdown: an inline formula did not paint");
            }
        }
    }
}

/// Where a picture `size` over glue `drawn` paints.
fn drawn_at(
    layout: &TextLayout,
    drawn: &Range<usize>,
    glue: Pixels,
    size: Size<Pixels>,
) -> Option<Bounds<Pixels>> {
    let (start, room) = place(layout, drawn, glue)?;
    let line = layout.line_height();
    let left = ((room - size.width) / 2.0).max(Pixels::ZERO);
    let origin = start + point(left, (line - size.height) / 2.0);
    Some(Bounds { origin, size })
}

/// Where glue `drawn` starts, and how wide it runs.
fn place(
    layout: &TextLayout,
    drawn: &Range<usize>,
    glue: Pixels,
) -> Option<(Point<Pixels>, Pixels)> {
    let first = layout.position_for_index(drawn.start)?;
    let next = layout.position_for_index(drawn.start + GLUE.len_utf8())?;
    let last = layout.position_for_index(drawn.end - GLUE.len_utf8())?;
    // A wrap's index reads as the previous line's end.
    let start = match first.y == next.y {
        true => first,
        false => point(layout.bounds().origin.x, next.y),
    };
    // A run wider than its line breaks inside it: the picture starts with it.
    let room = match start.y == last.y {
        true => last.x + glue - start.x,
        false => Pixels::ZERO,
    };
    Some((start, room))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_map_both_ways_around_a_formula() {
        let inline = Inline {
            text: "a x^2 b".into(),
            styles: vec![(2..5, Style::Math), (6..7, Style::Strong)],
            ..Inline::default()
        };
        let mut swaps = vec![(2..5, 0..0)];
        let drawn = shown(&inline, &mut swaps, &[GLUE.to_string().repeat(4)]);
        assert_eq!(drawn.text, format!("a {} b", GLUE.to_string().repeat(4)));
        let glue = GLUE.len_utf8() * 4;
        assert_eq!(swaps[0].1, 2..2 + glue);
        assert_eq!(
            drawn.styles[1].0,
            3 + glue..4 + glue,
            "the bold b moves past the glue"
        );
        assert_eq!(back(&swaps, 3), 2, "glue reads back to its formula");
        assert_eq!(back(&swaps, 3 + glue), 6);
        assert_eq!(forward(&swaps, 6), 3 + glue);
    }

    #[test]
    fn a_formula_cuts_after_top_level_relations_and_binary_signs() {
        let cut = |source: &str| -> Vec<String> {
            (pieces(source).into_iter())
                .map(|piece| source[piece].to_string())
                .collect()
        };
        assert_eq!(cut("A=98,183, C_{x=1}=7"), ["A=", "98,183, C_{x=1}=", "7"]);
        assert_eq!(cut(r"a \le b <= c"), [r"a \le", " b <=", " c"]);
        assert_eq!(cut("a+b-c"), ["a+", "b-", "c"]);
        assert_eq!(cut("-a = -b + -c"), ["-a =", " -b +", " -c"]);
        assert_eq!(cut("x^-1 + {-2} - (-3)"), ["x^-1 +", " {-2} -", " (-3)"]);
        assert_eq!(cut(r"a \cdot -b, -c \sin -x"), [r"a \cdot -b, -c \sin -x"]);
        assert_eq!(cut(r"a \, - \, b"), [r"a \, -", r" \, b"]);
        assert_eq!(
            cut(r"\left( a + b \right) - c"),
            [r"\left( a + b \right) -", " c"]
        );
        assert_eq!(cut(r"\left\{ a \right> b"), [r"\left\{ a \right> b"]);
        assert_eq!(
            cut(r"\begin{matrix} a = b \end{matrix} = x^="),
            [r"\begin{matrix} a = b \end{matrix} =", " x^=",]
        );
        assert_eq!(
            cut(r"a \over b = c"),
            [r"a \over b = c"],
            "the fraction spans"
        );
        assert_eq!(cut(r"a\,=\{b\}, "), [r"a\,=", r"\{b\}, "]);
        assert_eq!(cut("a = b}"), ["a = b}"], "unbalanced stays whole");
        assert_eq!(cut("x^2"), ["x^2"]);
    }

    #[test]
    fn a_relation_keeps_its_scripts_before_the_cut() {
        let cut = |source: &str| -> Vec<String> {
            (pieces(source).into_iter())
                .map(|piece| source[piece].to_string())
                .collect()
        };
        assert_eq!(cut(r"a \to^{n} b"), [r"a \to^{n}", " b"]);
        assert_eq!(cut(r"a \to^n_{k} b"), [r"a \to^n_{k}", " b"]);
        assert_eq!(cut(r"a =' b + _x c"), ["a ='", " b + _x", " c"]);
        assert_eq!(cut(r"a \sim\limits^{x} b"), [r"a \sim\limits^{x}", " b"]);
        assert_eq!(cut(r"a \to^{n}"), [r"a \to^{n}"]);
        assert_eq!(cut("a \\to² b"), ["a \\to²", " b"]);
        assert_eq!(cut("a =₁₂ b"), ["a =₁₂", " b"]);
        assert_eq!(cut("a =ᵢ b"), ["a =ᵢ", " b"]);
        // A command's arguments are unknown here: no cut after its script.
        assert_eq!(cut(r"a \to^\mathrm{n} b"), [r"a \to^\mathrm{n} b"]);
        assert_eq!(
            cut(r"a \to^\mathrm n b = c"),
            [r"a \to^\mathrm n b =", " c"]
        );
        assert_eq!(cut(r"a \to^\frac{1}{2} b"), [r"a \to^\frac{1}{2} b"]);
        assert_eq!(cut(r"a \to^\alpha b"), [r"a \to^\alpha b"]);
    }

    #[test]
    fn a_formula_its_pieces_would_change_stays_whole() {
        for source in [
            "a \\to^x\u{307}_i b",
            r"a = \frac-1 b",
            r"a = \binom=1 b",
            r"a = b \\ c = d",
            r"a = \bfseries b = c",
        ] {
            assert_eq!(pieces(source).len(), 1, "{source}");
        }
    }

    /// Every run of up to four tokens that breaks; the pieces must read as the whole does.
    #[test]
    fn pieces_read_as_the_whole_formula() {
        const TOKENS: [&str; 23] = [
            "a",
            "=",
            r"\to ",
            "+",
            "-",
            "^",
            "_",
            "'",
            "{",
            "}",
            r"\frac ",
            r"\mathrm ",
            r"\binom ",
            r"\alpha ",
            "x\u{307}",
            "\u{1D62}",
            "\u{B2}",
            r"\limits ",
            r"\left(",
            r"\right)",
            r"\displaystyle ",
            r"\over ",
            r"\\",
        ];
        let end = atoms(r"\mathord{}").expect("parses");
        let (mut runs, mut broken, mut wrong) = (vec![String::new()], 0, Vec::new());
        for _ in 0..4 {
            runs = (runs.iter())
                .flat_map(|run| TOKENS.map(|token| format!("{run}{token}")))
                .collect();
            for source in &runs {
                let cut = pieces(source);
                if cut.len() == 1 {
                    continue;
                }
                let Ok(whole) = atoms(source) else {
                    continue;
                };
                broken += 1;
                let last = cut.len() - 1;
                let read = cut.into_iter().enumerate().map(|(at, piece)| {
                    let after = if at < last { r"\mathord{}" } else { "" };
                    let mut atoms = atoms(&format!("{}{after}", &source[piece])).ok()?;
                    let ended = at == last || atoms.pop().as_ref() == end.first();
                    ended.then_some(atoms)
                });
                let read = read.collect::<Option<Vec<_>>>().map(|read| read.concat());
                let rows = whole.iter().any(|atom| atom["type"] == "cr");
                if rows || read.as_ref() != Some(&whole) {
                    wrong.push(source.clone());
                }
            }
        }
        assert!(broken > 0, "no run breaks");
        let some = &wrong[..wrong.len().min(40)];
        assert!(wrong.is_empty(), "{} of {broken}: {some:?}", wrong.len());
    }

    type Read = Box<dyn Fn(Point<Pixels>) -> (usize, usize)>;
    type Found = Rc<RefCell<Option<(Rc<RefCell<Option<Shown>>>, Read)>>>;

    /// Draws `text` with `math` a formula, `width` wide.
    struct Probe {
        text: &'static str,
        math: Range<usize>,
        width: f32,
        found: Found,
    }

    impl gpui::Render for Probe {
        fn render(
            &mut self,
            _: &mut Window,
            _: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            use gpui::{ParentElement as _, Styled as _};
            let inline = Inline {
                text: self.text.into(),
                styles: vec![(self.math.clone(), Style::Math)],
                ..Inline::default()
            };
            let (text, at) = MathText::new("probe".into(), inline, (None, None), Vec::new());
            *self.found.borrow_mut() = Some((text.shown.clone(), Box::new(at)));
            let shell = gpui::div()
                .w(gpui::px(self.width))
                .text_size(gpui::px(16.0));
            shell.child(text)
        }
    }

    fn laid(
        text: &'static str,
        math: Range<usize>,
        width: f32,
        cx: &mut gpui::TestAppContext,
    ) -> Found {
        cx.update(crate::theme::Theme::init);
        let found = Found::default();
        let held = found.clone();
        let (_, cx) = cx.add_window_view(move |_, _| Probe {
            text,
            math,
            width,
            found: held,
        });
        for _ in 0..4 {
            cx.run_until_parked();
            cx.update(|window, _| window.refresh());
        }
        found
    }

    #[gpui::test]
    fn a_formula_draws_over_glue_and_reads_back(cx: &mut gpui::TestAppContext) {
        let found = laid("a x^2 b", 2..5, 400.0, cx);
        let found = found.borrow();
        let (shown, at) = found.as_ref().expect("drawn");
        let shown = shown.borrow();
        let Shown { layout, swaps, .. } = shown.as_ref().expect("laid out");
        assert_eq!(swaps.len(), 1, "the formula typeset in place");
        let drawn = &swaps[0].1;
        let at_x = |ix| layout.position_for_index(ix).expect("on its line").x;
        let glue = at_x(drawn.end) - at_x(drawn.end - GLUE.len_utf8());
        let (start, room) = place(layout, drawn, glue).expect("placed");
        assert!(room > gpui::px(10.0), "glue holds the picture's width");
        let middle = point(start.x + room / 2.0, start.y + layout.line_height() / 2.0);
        assert_eq!(at(middle).0, 2, "a press on the picture is the formula");
    }

    #[gpui::test]
    fn a_formula_wrapped_whole_draws_on_its_line(cx: &mut gpui::TestAppContext) {
        let text = "aaaaaaaaaa \\sqrt{x^2+y^2} tail";
        let found = laid(text, 11..25, 160.0, cx);
        let found = found.borrow();
        let (shown, at) = found.as_ref().expect("drawn");
        let shown = shown.borrow();
        let Shown { layout, swaps, .. } = shown.as_ref().expect("laid out");
        let drawn = &swaps[0].1;
        let line = layout.line_height();
        let last = layout.position_for_index(drawn.end - GLUE.len_utf8());
        assert_eq!(last.expect("its glue").y, layout.bounds().top() + line);
        let (start, _) = place(layout, drawn, gpui::px(0.0)).expect("placed");
        assert_eq!(
            start,
            point(layout.bounds().left(), layout.bounds().top() + line),
            "the picture starts the second line"
        );
        assert_eq!(at(start + point(gpui::px(2.0), line / 2.0)).0, 11);
    }

    /// Each picture where it paints, and where the text after `tail` starts.
    fn painted(shown: &Shown, tail: &str) -> (Vec<Bounds<Pixels>>, Point<Pixels>) {
        let Shown {
            layout,
            pictures,
            glue,
            ..
        } = shown;
        let pictures = (pictures.iter())
            .map(|(_, size, drawn)| drawn_at(layout, drawn, *glue, *size).expect("placed"))
            .collect();
        let after = layout.position_for_index(layout.len() - tail.len());
        (pictures, after.expect("the tail"))
    }

    /// Whether `picture` covers the line where `at` starts, past `at`.
    fn over(picture: &Bounds<Pixels>, at: Point<Pixels>, line: Pixels) -> bool {
        let across = picture.top() < at.y + line && picture.bottom() > at.y;
        across && picture.right() > at.x + gpui::px(0.5)
    }

    const TAIL: &str = "\u{FF09}\u{3002}";

    #[gpui::test]
    fn a_long_formula_breaks_after_its_relations(cx: &mut gpui::TestAppContext) {
        const LONG: &str = "Search\u{FF1A}A=98,183,759.375000641, G=30,593,483.284145236, \
            L=4,127,689.9737287806, C_{\\text{pred}}=71,717,966.064584181, \
            C_J=71,717,966.064643785\u{FF09}\u{3002}";
        let math = LONG.find('A').expect("a formula")..LONG.len() - TAIL.len();
        let found = laid(LONG, math, 300.0, cx);
        let found = found.borrow();
        let (shown, _) = found.as_ref().expect("drawn");
        let shown = shown.borrow();
        let shown = shown.as_ref().expect("laid out");
        let (pictures, tail) = painted(shown, TAIL);
        let (left, line) = (shown.layout.bounds().left(), shown.layout.line_height());
        assert_eq!(pictures.len(), 6, "typeset after each =: {pictures:?}");
        let right = shown.layout.bounds().right();
        let mut rows: Vec<_> = pictures.iter().map(|picture| picture.top()).collect();
        rows.dedup();
        assert!(rows.len() > 1, "the pieces wrap: {pictures:?}");
        for (ix, picture) in pictures.iter().enumerate() {
            assert!(
                picture.left() >= left,
                "piece {ix} inside the text: {picture:?}"
            );
            assert!(
                picture.right() <= right,
                "piece {ix} fits its line: {picture:?}"
            );
            assert!(!over(picture, tail, line), "piece {ix} clear of {tail:?}");
            if let Some(next) = pictures.get(ix + 1) {
                let at = point(next.left(), next.top());
                assert!(!over(picture, at, line), "piece {ix} clear of the next");
            }
        }
    }

    #[test]
    fn a_pieces_end_keeps_the_space_after_its_sign() {
        let svg = |tex: &str| crate::formula_svg(tex, false).expect("typesets");
        for piece in ["a =", "a +", r"a \to^{n}"] {
            let ended = svg(&format!(r"{piece}\mathord{{}}"));
            assert_eq!(ended, svg(&format!("{piece}{{}}")), "{piece}");
            assert_ne!(ended, svg(piece), "{piece} alone sets no space after it");
        }
    }

    #[gpui::test]
    fn a_cut_inside_an_argument_keeps_the_formula_whole(cx: &mut gpui::TestAppContext) {
        for (text, pieces) in [
            (r"a \to^\frac-1 b", 1),
            (r"a = \frac-1 b", 1),
            (r"a = \binom=1 b", 1),
            (r"a = \frac{-}{1} b", 2),
        ] {
            let found = laid(text, 0..text.len(), 400.0, cx);
            let found = found.borrow();
            let (shown, _) = found.as_ref().expect("drawn");
            let shown = shown.borrow();
            let shown = shown.as_ref().expect("laid out");
            assert_eq!(shown.pictures.len(), pieces, "{text}");
        }
    }

    #[gpui::test]
    fn an_edited_formula_is_cut_anew(cx: &mut gpui::TestAppContext) {
        cx.update(crate::theme::Theme::init);
        let found = Found::default();
        let held = found.clone();
        let (probe, cx) = cx.add_window_view(move |_, _| Probe {
            text: "a = b",
            math: 0..5,
            width: 400.0,
            found: held,
        });
        for (text, count) in [("a = b", 2), ("a = b + c", 3), ("abcde", 1)] {
            probe.update(cx, |probe, cx| {
                (probe.text, probe.math) = (text, 0..text.len());
                cx.notify();
            });
            for _ in 0..4 {
                cx.run_until_parked();
                cx.update(|window, _| window.refresh());
            }
            let found = found.borrow();
            let shown = found.as_ref().expect("drawn").0.borrow();
            let shown = shown.as_ref().expect("laid out");
            assert_eq!(shown.pictures.len(), count, "{text}");
        }
    }

    #[gpui::test]
    fn a_piece_wider_than_its_line_draws_inside_the_text(cx: &mut gpui::TestAppContext) {
        const WIDE: &str = "Search\u{FF1A}\\sqrt{123456789012345678901234567890123456789012345678901234567890}\u{FF09}\u{3002}";
        let math = WIDE.find('\\').expect("a formula")..WIDE.len() - TAIL.len();
        let found = laid(WIDE, math, 120.0, cx);
        let found = found.borrow();
        let (shown, _) = found.as_ref().expect("drawn");
        let shown = shown.borrow();
        let shown = shown.as_ref().expect("laid out");
        let (pictures, tail) = painted(shown, TAIL);
        let (left, line) = (shown.layout.bounds().left(), shown.layout.line_height());
        let [picture] = pictures.as_slice() else {
            panic!("one piece: {pictures:?}");
        };
        assert!(picture.size.width > gpui::px(120.0), "wider than its line");
        assert!(picture.left() >= left, "inside the text: {picture:?}");
        assert!(!over(picture, tail, line), "clear of {tail:?}: {picture:?}");
    }

    #[gpui::test]
    fn a_failed_formula_says_why_after_its_tex(cx: &mut gpui::TestAppContext) {
        let found = laid("a x^2^3 b", 2..7, 400.0, cx);
        let found = found.borrow();
        let (shown, _) = found.as_ref().expect("drawn");
        let shown = shown.borrow();
        let Shown { layout, swaps, .. } = shown.as_ref().expect("laid out");
        assert_eq!(swaps[0].0, 7..7, "the TeX stays; the reason follows");
        let text = layout.wrapped_text();
        assert!(
            text.starts_with("a x^2^3 (") && text.ends_with(") b"),
            "{text:?}"
        );
        assert!(text.contains(" at "), "where RaTeX stopped: {text:?}");
    }
}
