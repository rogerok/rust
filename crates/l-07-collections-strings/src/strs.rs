/// Склеивает куски в навигационную цепочку с разделителем " > ".
/// Пустой срез даёт пустую строку.
pub fn breadcrumb(parts: &[&str]) -> String {
    let mut vec = String::new();

    if parts.is_empty() {
        return String::new();
    }

    if parts.len() == 1 {
        return String::from(parts[0]);
    }

    for (idx, &word) in parts.iter().enumerate() {
        if idx == parts.len() - 1 {
            vec.push_str(word)
        } else {
            vec.push_str(format!("{} > ", word).as_str());
        }
    }

    vec
}

/// Возвращает пару (длина в байтах, длина в символах).
pub fn char_stats(s: &str) -> (usize, usize) {
    (s.len(), s.chars().count())
}

/// Возвращает первые max_chars символов строки без паники
/// на любых UTF-8 данных. Если строка короче, возвращает её целиком.
pub fn clip(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_index, _)) => &s[..byte_index],
        None => s,
    }
}
