include!(concat!(env!("OUT_DIR"), "/names.rs"));

/// Generate one filename stem per document, shared by source and export suggestions.
pub fn generated_stem(seed: u64) -> String {
    stem(seed, FIRST, SECOND)
}

fn stem(seed: u64, first: &[&str], second: &[&str]) -> String {
    let mut rng = fastrand::Rng::with_seed(seed);
    match (rng.choice(first), rng.choice(second)) {
        (Some(a), Some(b)) => format!("{a}-{b}"),
        _ => "equation".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_stem_uses_both_lists_and_falls_back_for_empty_lists() {
        assert_eq!(stem(0, &["silver"], &["fox"]), "silver-fox");
        assert_eq!(stem(0, &[], &["fox"]), "equation");
        assert_eq!(stem(0, &["silver"], &[]), "equation");
        assert!(generated_stem(42).contains('-'));
    }
}
