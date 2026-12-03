//! Suggestions: the style token nearest to a word that is not one.

use super::tokens::STYLE_TOKENS;

/// The style token within a few edits of `word`: one edit for every three
/// characters, and at least one.
pub(super) fn nearest(word: &str) -> Option<&'static str> {
    let limit = (word.chars().count() / 3).max(1);
    let scored = STYLE_TOKENS
        .iter()
        .map(|token| (distance(word, token), *token));
    let (edits, token) = scored.min_by_key(|(edits, _)| *edits)?;
    (edits <= limit).then_some(token)
}

/// How many edits turn `a` into `b`. An edit inserts, deletes or replaces
/// one character, or swaps two neighbours.
pub(super) fn distance(a: &str, b: &str) -> usize {
    let mut grid = Grid::new(a, b);
    let (rows, columns) = (grid.a.len(), grid.b.len());
    let cells = (0..=rows).flat_map(|i| (0..=columns).map(move |j| (i, j)));
    for (i, j) in cells {
        let index = grid.index(i, j);
        grid.cells[index] = grid.cell(i, j);
    }
    grid.cells[grid.index(rows, columns)]
}

/// The distances between every prefix of `a` and every prefix of `b`,
/// filled row by row.
struct Grid {
    a: Vec<char>,
    b: Vec<char>,
    cells: Vec<usize>,
}

impl Grid {
    fn new(a: &str, b: &str) -> Self {
        let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
        let cells = vec![0; (a.len() + 1) * (b.len() + 1)];
        Grid { a, b, cells }
    }

    fn index(&self, i: usize, j: usize) -> usize {
        i * (self.b.len() + 1) + j
    }

    /// The distance between the first `i` characters of `a` and the first
    /// `j` of `b`, from the cells before it.
    fn cell(&self, i: usize, j: usize) -> usize {
        if i == 0 || j == 0 {
            return i + j;
        }
        let at = |i, j| self.cells[self.index(i, j)];
        let replaced = at(i - 1, j - 1) + usize::from(self.a[i - 1] != self.b[j - 1]);
        let best = replaced.min(at(i - 1, j) + 1).min(at(i, j - 1) + 1);
        let swapped = self.ends_swapped(i, j).then(|| at(i - 2, j - 2) + 1);
        swapped.map_or(best, |swapped| best.min(swapped))
    }

    /// Whether the last two of the first `i` characters of `a` are the last
    /// two of the first `j` of `b`, the other way round.
    fn ends_swapped(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.a, &self.b);
        i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1]
    }
}
