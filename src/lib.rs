//! A small crate for trying throng. `slugify` has a known gap, written up in TASK.md:
//! a swarm fixes it and throng only hands the change back once `cargo test` passes.

/// Lowercases `title` and joins its words with `-`.
pub fn slugify(title: &str) -> String {
    title
        .split(' ')
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

/// Counts the words in `text`.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugify_simple_title() {
        assert_eq!(slugify("Hello World"), "hello-world");
    }

    #[test]
    fn counts_words() {
        assert_eq!(word_count("one two  three"), 3);
    }
}
