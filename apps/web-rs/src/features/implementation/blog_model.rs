//! Pure rules of «Блог · Компания» (React `editable-list-keys.ts` and
//! `blog-article.tsx`).

use chrono::Datelike;
use guru_contracts::NaiveDate;

use super::plan_model::day_label;

/// Rows that the API knows only by their position. A row keeps its number while
/// its text is saved, and when others are added or removed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    /// The text of a row with its occurrence, and its number.
    rows: Vec<((String, usize), u32)>,
    last: u32,
}

impl Rows {
    pub fn next(&self, texts: &[String]) -> Self {
        let mut keys: Vec<(String, usize)> = Vec::new();
        for text in texts {
            let earlier = keys.iter().filter(|(known, _)| known == text).count();
            keys.push((text.clone(), earlier));
        }
        let known = |key: &(String, usize)| {
            let mut rows = self.rows.iter();
            rows.find(|(old, _)| old == key).map(|(_, id)| *id)
        };
        let retained: Vec<u32> = keys.iter().filter_map(known).collect();
        let same_length = keys.len() == self.rows.len();
        let mut last = self.last;
        let rows = keys.into_iter().enumerate().map(|(at, key)| {
            // A saved text changes its row in place.
            let edited = || {
                let (_, id) = self.rows.get(at).filter(|_| same_length)?;
                (!retained.contains(id)).then_some(*id)
            };
            let id = known(&key).or_else(edited).unwrap_or_else(|| {
                last += 1;
                last
            });
            (key, id)
        });
        let rows = rows.collect();
        Self { rows, last }
    }

    pub fn ids(&self) -> Vec<u32> {
        self.rows.iter().map(|(_, id)| *id).collect()
    }

    pub fn position(&self, id: u32) -> Option<usize> {
        self.rows.iter().position(|(_, known)| *known == id)
    }
}

/// Rows told apart by their text, repeated ones by their occurrence (React
/// `withListKeys`).
pub fn occurrences<T: Clone + PartialEq>(rows: &[T]) -> Vec<(T, usize)> {
    let keys = rows.iter().enumerate().map(|(at, row)| {
        let earlier = rows[..at].iter().filter(|known| *known == row);
        (row.clone(), earlier.count())
    });
    keys.collect()
}

/// «24 декабря 2026 г.»
pub fn publication_day(date: NaiveDate) -> String {
    format!("{} {} г.", day_label(date), date.year())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(steps: &[&[&str]]) -> Vec<Vec<u32>> {
        let mut rows = Rows::default();
        let steps = steps.iter().map(|texts| {
            let texts: Vec<String> = texts.iter().map(|text| (*text).to_owned()).collect();
            rows = rows.next(&texts);
            rows.ids()
        });
        steps.collect()
    }

    #[test]
    fn a_row_keeps_its_number() {
        assert_eq!(
            rows(&[&["a", "b"], &["a", "c"], &["a", "c", ""], &["c", ""]]),
            [vec![1, 2], vec![1, 2], vec![1, 2, 3], vec![2, 3]]
        );
        // Equal rows are told apart by their order: the last one here moves up, so
        // the edited one is new.
        assert_eq!(
            rows(&[&["", ""], &["", "", ""], &["", "x", ""]]),
            [vec![1, 2], vec![1, 2, 3], vec![1, 4, 2]]
        );
    }

    #[test]
    fn repeated_rows_are_counted() {
        assert_eq!(
            occurrences(&["", "a", "", ""]),
            [("", 0), ("a", 0), ("", 1), ("", 2)]
        );
    }

    #[test]
    fn a_publication_day_is_written_out() {
        let day = publication_day("2026-05-09".parse().unwrap());
        assert_eq!(day, "9 мая 2026 г.");
    }
}
