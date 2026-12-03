//! Lists that show only their most recent entries (issue #304, ADR-238): one
//! more is read than is listed, so the response can say that older ones
//! were left out, instead of a cut list passing for a complete one. Where
//! the reader sees only some of the rows read, the cut is decided on those
//! shown, read page after page until one more than the limit is found or
//! none are left: neither the count nor the cut says anything of the rest.

/// What to read to list at most `limit`: one more, whose presence says that
/// older ones exist.
pub fn read_limit(limit: u32) -> i64 {
    i64::from(limit) + 1
}

/// The first `limit` of `rows`, read with [`read_limit`] and newest first,
/// with `Some(limit)` when older ones were left out.
pub fn most_recent<T>(mut rows: Vec<T>, limit: u32) -> (Vec<T>, Option<u32>) {
    let kept = usize::try_from(limit).unwrap_or(usize::MAX);
    if rows.len() > kept {
        rows.truncate(kept);
        (rows, Some(limit))
    } else {
        (rows, None)
    }
}

/// The rows of a list the reader sees only some of, read page after page
/// in a stable order, newest first, until one more than `limit` is shown or
/// none are left: rows the reader is not shown never count.
pub struct ShownPages<T> {
    limit: u32,
    kept: Vec<T>,
    offset: i64,
    done: bool,
}

impl<T> ShownPages<T> {
    pub fn new(limit: u32) -> Self {
        Self {
            limit,
            kept: Vec::new(),
            offset: 0,
            done: false,
        }
    }

    /// The page to read next, its offset and how many rows, or `None` once
    /// the list is decided.
    pub fn next(&self) -> Option<(i64, i64)> {
        (!self.done).then_some((self.offset, read_limit(self.limit)))
    }

    /// Takes the page read, keeping the rows the reader is `shown`.
    pub fn take(&mut self, rows: Vec<T>, shown: impl Fn(&T) -> bool) {
        let page = read_limit(self.limit);
        let last = i64::try_from(rows.len()).unwrap_or(i64::MAX) < page;
        self.kept.extend(rows.into_iter().filter(|row| shown(row)));
        let wanted = usize::try_from(page).unwrap_or(usize::MAX);
        self.done = last || self.kept.len() >= wanted;
        self.offset += page;
    }

    /// The first `limit` rows shown, with `Some(limit)` when older ones
    /// shown to the reader were left out.
    pub fn listed(self) -> (Vec<T>, Option<u32>) {
        most_recent(self.kept, self.limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_more_read_says_older_ones_were_left_out() {
        assert_eq!(read_limit(3), 4);
        assert_eq!(most_recent(vec![1, 2, 3, 4], 3), (vec![1, 2, 3], Some(3)));
        // Exactly as many as listed: none left out.
        assert_eq!(most_recent(vec![1, 2, 3], 3), (vec![1, 2, 3], None));
        assert_eq!(most_recent(Vec::<i32>::new(), 3), (vec![], None));
    }

    /// `rows`, newest first, read page after page, the even ones shown;
    /// with the pages read.
    fn even(rows: &[i32], limit: u32) -> (Vec<i32>, Option<u32>, usize) {
        let mut pages = ShownPages::new(limit);
        let mut read = 0;
        while let Some((offset, count)) = pages.next() {
            read += 1;
            let from = usize::try_from(offset).unwrap().min(rows.len());
            let to = usize::try_from(offset + count).unwrap().min(rows.len());
            pages.take(rows[from..to].to_vec(), |row| row % 2 == 0);
        }
        let (kept, cut) = pages.listed();
        (kept, cut, read)
    }

    #[test]
    fn rows_not_shown_never_count() {
        let rows: Vec<i32> = (1..=20).collect();
        // Three even ones and one more: cut, after two pages of four.
        assert_eq!(even(&rows, 3), (vec![2, 4, 6], Some(3), 2));
        // Ten even ones in all: complete, every page read.
        assert_eq!(
            even(&rows, 10),
            ((1..=10).map(|n| n * 2).collect(), None, 2)
        );
        // As many rows read as the limit and one, but only half of them
        // shown: never said cut, once the next page says none are left.
        assert_eq!(even(&rows[..4], 3), (vec![2, 4], None, 2));
        assert_eq!(even(&[], 3), (vec![], None, 1));
    }
}
