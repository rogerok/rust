use std::collections::HashMap;

/// Считает, сколько раз каждое слово встречается в тексте.
/// Слова разделены пробельными символами, регистр не различается:
/// ключ в карте всегда в нижнем регистре.
pub fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut map: HashMap<String, usize> = HashMap::new();

    for word in text.split_whitespace() {
        *map.entry(word.to_lowercase()).or_insert(0) += 1
    }

    map
}
