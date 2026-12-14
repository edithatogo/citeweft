//! Bounded numeric citation-group parsing shared by document adapters.

/// Expand the contents of one bracketed numeric citation group atomically.
///
/// Positive decimal integers, comma groups and ascending inclusive hyphen or
/// en-dash ranges are accepted. Repeated members are preserved. `allow_em_dash`
/// enables the additional range separator used by some downstream adapters.
/// `max_members` bounds expansion before allocation; zero admits no group.
///
/// Returns `None` for a malformed, zero-valued, overflowing or oversized group.
/// Bracket scanning, input-byte limits, source spans and reference identity
/// remain the caller's responsibility. An accepted ordinal proves no support.
pub fn parse_numeric_group(
    content: &str,
    max_members: usize,
    allow_em_dash: bool,
) -> Option<Vec<usize>> {
    fn number(value: &str) -> Option<usize> {
        let value = value.trim();
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        value.parse::<usize>().ok().filter(|n| *n > 0)
    }

    let mut ordinals = Vec::new();
    for member in content.split(',') {
        let mut parts =
            member.split(|ch| ch == '-' || ch == '–' || (allow_em_dash && ch == '—'));
        let first = number(parts.next()?)?;
        let last = match parts.next() {
            Some(last) => number(last)?,
            None => first,
        };
        if parts.next().is_some() {
            return None;
        }
        let count = last.checked_sub(first)?.checked_add(1)?;
        if count > max_members.checked_sub(ordinals.len())? {
            return None;
        }
        ordinals.extend(first..=last);
    }
    Some(ordinals)
}

#[cfg(test)]
mod tests {
    use super::parse_numeric_group;

    #[test]
    fn preserves_consumer_limits_and_dash_policy() {
        assert_eq!(
            parse_numeric_group("1, 3–5,1", 256, false),
            Some(vec![1, 3, 4, 5, 1])
        );
        assert_eq!(parse_numeric_group("1—3", 256, false), None);
        assert_eq!(parse_numeric_group("1—3", 1000, true), Some(vec![1, 2, 3]));
        assert_eq!(
            parse_numeric_group("1-256", 256, false).map(|v| v.len()),
            Some(256)
        );
        assert_eq!(parse_numeric_group("1-257", 256, false), None);
        assert_eq!(
            parse_numeric_group("1-1000", 1000, true).map(|v| v.len()),
            Some(1000)
        );
        assert_eq!(parse_numeric_group("1-1001", 1000, true), None);
        assert_eq!(parse_numeric_group("1", 0, false), None);
    }

    #[test]
    fn rejects_whole_group_without_partial_members() {
        for input in ["", "0", "1,,2", "3-1", "1-2-3", "[1]", "1,2x", "-1", "١"] {
            assert_eq!(parse_numeric_group(input, 256, false), None, "{input}");
        }
        assert_eq!(
            parse_numeric_group(&format!("{}0", usize::MAX), 256, false),
            None
        );
        assert_eq!(
            parse_numeric_group(&format!("1-{}", usize::MAX), 256, false),
            None
        );
        assert_eq!(
            parse_numeric_group(&usize::MAX.to_string(), 1, false),
            Some(vec![usize::MAX])
        );
    }
}
