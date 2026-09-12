// crates/tui/src/fuzzy.rs
//! Lightweight case-insensitive fuzzy matcher for the task search box.
//! Not a full fzf-style algorithm — a simple subsequence match with a
//! score that rewards contiguous runs and matches near the start of the
//! string. Good enough for filtering a task board without pulling in an
//! external fuzzy-matching crate.

/// Returns a score if every character of `query` appears in `haystack`
/// in order (case-insensitively), or `None` if it doesn't match at all.
/// Higher score = better match. An empty query always matches with
/// score 0 (used as "no filter" by the caller).
pub fn fuzzy_match(haystack: &str, query: &str) -> Option<i64> {
    let query = query.trim();
    if query.is_empty() {
        return Some(0);
    }

    let hay_lower: Vec<char> = haystack.to_lowercase().chars().collect();
    let query_lower: Vec<char> = query.to_lowercase().chars().collect();

    let mut score: i64 = 0;
    let mut hay_idx = 0;
    let mut last_match_idx: Option<usize> = None;
    let mut consecutive: i64 = 0;

    for &qc in &query_lower {
        let mut found = None;
        while hay_idx < hay_lower.len() {
            if hay_lower[hay_idx] == qc {
                found = Some(hay_idx);
                break;
            }
            hay_idx += 1;
        }
        let idx = found?;

        if let Some(last) = last_match_idx {
            if idx == last + 1 {
                consecutive += 1;
                score += 5 + consecutive * 2;
            } else {
                consecutive = 0;
                score += 1;
            }
        } else {
            score += if idx == 0 { 10 } else { 1 };
        }

        last_match_idx = Some(idx);
        hay_idx = idx + 1;
    }

    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(fuzzy_match("anything", ""), Some(0));
    }

    #[test]
    fn exact_substring_matches() {
        assert!(fuzzy_match("Fix login bug", "login").is_some());
    }

    #[test]
    fn case_insensitive() {
        assert!(fuzzy_match("Fix Login Bug", "LOGIN").is_some());
    }

    #[test]
    fn out_of_order_subsequence_fails() {
        assert!(fuzzy_match("login", "ogl").is_none());
    }

    #[test]
    fn non_matching_returns_none() {
        assert!(fuzzy_match("login", "xyz").is_none());
    }

    #[test]
    fn prefix_match_scores_higher_than_middle_match() {
        let prefix = fuzzy_match("login page", "log").unwrap();
        let middle = fuzzy_match("the login page", "log").unwrap();
        assert!(prefix > middle);
    }
}
