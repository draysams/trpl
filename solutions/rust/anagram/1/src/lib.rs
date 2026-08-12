use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let lower_word = word.to_lowercase();
    let sorted_lower_word = sort_word(&lower_word);
    let mut found_anagrams = HashSet::new();
    for &candidate in possible_anagrams {
        let lower_candidate = candidate.to_lowercase();
        if lower_word == lower_candidate {
            continue;
        }

        let sorted_candidate = sort_word(&lower_candidate);
        if sorted_candidate == sorted_lower_word {
            found_anagrams.insert(candidate);
        }
    }
    found_anagrams
}

fn sort_word(word: &str) -> Vec<char> {
    let mut char_vec: Vec<char> = word.chars().collect();
    char_vec.sort_unstable();
    char_vec
}
