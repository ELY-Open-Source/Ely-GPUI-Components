//! Indentation code folds in diffs.

use std::collections::{BTreeMap, BTreeSet};

use gpui::SharedString;

use crate::{
    diff::{DiffLine, Stretch, pair_places},
    rows::Shown,
    viewer::DiffSide,
};

/// Foldable blocks of the old and new texts, as 1-based `(header, end)` lines.
pub(crate) struct CodeFolds {
    old: Vec<(usize, usize)>,
    new: Vec<(usize, usize)>,
    pairs: Vec<(Option<usize>, Option<usize>)>,
}

impl CodeFolds {
    /// Reads foldable indentation blocks from every line in `stretches`.
    pub(crate) fn from_stretches(stretches: &[Stretch]) -> Self {
        let mut old = BTreeMap::new();
        let mut new = BTreeMap::new();
        let mut pairs = Vec::new();
        for stretch in stretches {
            let lines = match stretch {
                Stretch::Hunk { lines, .. } | Stretch::Folded(lines) => lines,
            };
            for line in lines {
                if let Some(number) = line.old {
                    old.entry(number).or_insert_with(|| line.text.clone());
                }
                if let Some(number) = line.new {
                    new.entry(number).or_insert_with(|| line.text.clone());
                }
            }
            for (left, right) in pair_places(lines) {
                let old = left.and_then(|ix| lines[ix].old);
                let new = right.and_then(|ix| lines[ix].new);
                if old.is_some() || new.is_some() {
                    pairs.push((old, new));
                }
            }
        }
        Self {
            old: folds(old),
            new: folds(new),
            pairs,
        }
    }

    fn ranges(&self, side: DiffSide) -> &[(usize, usize)] {
        match side {
            DiffSide::Old => &self.old,
            DiffSide::New => &self.new,
        }
    }

    /// Whether `line` opens a foldable block on `side`.
    pub(crate) fn starts(&self, side: DiffSide, line: usize) -> bool {
        self.range(side, line).is_some()
    }

    fn range(&self, side: DiffSide, line: usize) -> Option<(usize, usize)> {
        let ranges = self.ranges(side);
        ranges
            .binary_search_by_key(&line, |&(start, _)| start)
            .ok()
            .map(|index| ranges[index])
    }
}

fn folds(lines: BTreeMap<usize, SharedString>) -> Vec<(usize, usize)> {
    let lines: Vec<(usize, SharedString)> = lines.into_iter().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    let text = lines
        .iter()
        .map(|(_, line)| line.as_ref())
        .collect::<Vec<_>>()
        .join("\n");
    ely_editor::fold_ranges(&text)
        .into_iter()
        .filter_map(|(start, end)| Some((lines.get(start)?.0, lines.get(end)?.0)))
        .collect()
}

/// Lines hidden by the owner's folded code headers.
pub(crate) struct Hidden {
    old: BTreeSet<usize>,
    new: BTreeSet<usize>,
}

impl Hidden {
    /// Resolves `folded` headers against `folds`; unknown headers are ignored.
    pub(crate) fn new(folds: &CodeFolds, folded: &[(DiffSide, usize)]) -> Self {
        let mut row_of_old = BTreeMap::new();
        let mut row_of_new = BTreeMap::new();
        for (row, &(old, new)) in folds.pairs.iter().enumerate() {
            if let Some(line) = old {
                row_of_old.entry(line).or_insert(row);
            }
            if let Some(line) = new {
                row_of_new.entry(line).or_insert(row);
            }
        }
        let row_of = |side: DiffSide, line: usize| match side {
            DiffSide::Old => row_of_old.get(&line).copied(),
            DiffSide::New => row_of_new.get(&line).copied(),
        };
        let mut old = BTreeSet::new();
        let mut new = BTreeSet::new();
        for &(side, header) in folded {
            let Some((_, own_end)) = folds.range(side, header) else {
                continue;
            };
            let (Some(start_row), Some(end_row)) = (row_of(side, header), row_of(side, own_end))
            else {
                continue;
            };
            let other = match side {
                DiffSide::Old => DiffSide::New,
                DiffSide::New => DiffSide::Old,
            };
            let other_end = folds.pairs.get(start_row).and_then(|&(old, new)| {
                let line = match other {
                    DiffSide::Old => old,
                    DiffSide::New => new,
                }?;
                let (_, end) = folds.range(other, line)?;
                row_of(other, end)
            });
            let end_row = other_end.map_or(end_row, |other| end_row.max(other));
            if end_row <= start_row {
                continue;
            }
            for &(old_line, new_line) in &folds.pairs[start_row + 1..=end_row] {
                if let Some(line) = old_line {
                    old.insert(line);
                }
                if let Some(line) = new_line {
                    new.insert(line);
                }
            }
        }
        Self { old, new }
    }

    fn lines(&self, side: DiffSide) -> &BTreeSet<usize> {
        match side {
            DiffSide::Old => &self.old,
            DiffSide::New => &self.new,
        }
    }

    fn contains(&self, side: DiffSide, line: usize) -> bool {
        self.lines(side).contains(&line)
    }
}

fn line_hidden(line: &DiffLine, hidden: &Hidden) -> bool {
    line.old
        .is_some_and(|line| hidden.contains(DiffSide::Old, line))
        || line
            .new
            .is_some_and(|line| hidden.contains(DiffSide::New, line))
}

fn pair_hidden(
    left: Option<&(crate::rows::Place, DiffLine)>,
    right: Option<&(crate::rows::Place, DiffLine)>,
    hidden: &Hidden,
) -> bool {
    left.and_then(|(_, line)| line.old)
        .is_some_and(|line| hidden.contains(DiffSide::Old, line))
        || right
            .and_then(|(_, line)| line.new)
            .is_some_and(|line| hidden.contains(DiffSide::New, line))
}

/// Drops rows hidden by code folds; a note follows the line it was attached to.
pub(crate) fn visible_rows(rows: Vec<Shown>, hidden: &Hidden) -> Vec<Shown> {
    let mut out = Vec::with_capacity(rows.len());
    let mut previous_hidden = false;
    for row in rows {
        match &row {
            Shown::Line(_, line) => {
                previous_hidden = line_hidden(line, hidden);
                if !previous_hidden {
                    out.push(row);
                }
            }
            Shown::Pair(left, right) => {
                previous_hidden = pair_hidden(left.as_ref(), right.as_ref(), hidden);
                if !previous_hidden {
                    out.push(row);
                }
            }
            Shown::Note { .. } => {
                if !previous_hidden {
                    out.push(row);
                }
            }
            Shown::Header(..) | Shown::Fold(_) => {
                previous_hidden = false;
                out.push(row);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        diff::diff,
        rows::{ShownOptions, shown},
        viewer::DiffLayout,
    };

    const OLD: &str = "CREATE TABLE users (\n    id INT,\n    name TEXT\n);\n";
    const NEW: &str = "CREATE TABLE users (\n    id BIGINT,\n    name TEXT,\n    email TEXT\n);\n";

    #[test]
    fn indentation_blocks_fold_in_both_versions() {
        let folds = CodeFolds::from_stretches(&diff(OLD, NEW, 3));
        assert!(folds.starts(DiffSide::Old, 1));
        assert!(folds.starts(DiffSide::New, 1));
        assert!(!folds.starts(DiffSide::New, 2));
        assert_eq!(folds.range(DiffSide::New, 1), Some((1, 4)));
    }

    #[test]
    fn folding_a_block_hides_only_its_body_rows() {
        let stretches = diff(OLD, NEW, 3);
        let folds = CodeFolds::from_stretches(&stretches);
        let hidden = Hidden::new(&folds, &[(DiffSide::New, 1)]);
        let rows = shown(
            &stretches,
            ShownOptions {
                layout: DiffLayout::Unified,
                open: &[],
                closable: false,
                notes: true,
                folds: false,
                headers: true,
            },
        );
        let rows = visible_rows(rows, &hidden);
        let visible_lines = rows
            .iter()
            .filter_map(|row| match row {
                Shown::Line(_, line) => line.new.or(line.old),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(visible_lines, [1, 5]);
        assert_eq!(rows.len(), 3, "header plus the opening and closing rows");
    }

    #[test]
    fn folding_old_also_hides_added_new_body_rows() {
        let stretches = diff(OLD, NEW, 3);
        let folds = CodeFolds::from_stretches(&stretches);
        let hidden = Hidden::new(&folds, &[(DiffSide::Old, 1)]);
        let rows = visible_rows(
            shown(
                &stretches,
                ShownOptions {
                    layout: DiffLayout::Unified,
                    open: &[],
                    closable: false,
                    notes: true,
                    folds: false,
                    headers: true,
                },
            ),
            &hidden,
        );
        let visible_lines = rows
            .iter()
            .filter_map(|row| match row {
                Shown::Line(_, line) => line.new.or(line.old),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(visible_lines, [1, 5]);
    }
}
