//! Lists that show only their most recent entries (issue #304, ADR-238): one
//! more is read than is listed, so the response can say that older ones
//! were left out, instead of a cut list passing for a complete one.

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
}
