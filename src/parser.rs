use regex::Regex;
use std::collections::HashMap;
pub fn get_five_lines(content: Vec<String>, index: usize) -> Vec<String> {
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
    not_translated_lines: Vec<String>,
    hash_map: HashMap<String, String>,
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
/// Returns string if is
pub fn filter_numbers(maybe_int: String) -> String {
    if maybe_int.parse::<i32>().is_ok() {
        return String::new();
    }
    maybe_int
}
pub fn filter_dates(maybe_date: String) -> String {
    let re = Regex::new(r"^\d{2}:\d{2}:\d{2},\d{3} --> \d{2}:\d{2}:\d{2},\d{3}$").unwrap();

    let is_timestamp = re.is_match(maybe_date.trim());
    if is_timestamp {
        return String::new();
    }
    maybe_date
}
