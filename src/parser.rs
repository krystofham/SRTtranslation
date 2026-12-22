use std::collections::HashMap;
/// Return 5 lines closest to
pub fn get_five_lines(content: &Vec<String>, index: usize) -> Vec<String> {
    let len = content.len();
    if len == 0 {
        return Vec::new();
    }
    let mut start = if index >= 2 { index - 2 } else { 0 };
    let end = (start + 5).min(len);
    // If not enough lines at the end, shift window up
    if end - start < 5 && end == len {
        start = end.saturating_sub(5);
    }
    content[start..end].to_vec()
}

pub fn get_translated_lines(
    not_translated_lines: &Vec<String>,
    hash_map: &HashMap<String, String>,
) -> Vec<String> {
    not_translated_lines
        .iter()
        .map(|phrase| translate(phrase, &hash_map))
        .collect()
}

fn translate(phrase: &String, map: &HashMap<String, String>) -> String {
    match map.get(phrase) {
        Some(translation) => translation.clone(),
        None => String::new(),
    }
}
