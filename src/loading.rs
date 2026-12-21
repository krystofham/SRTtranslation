use crate::parser;
use std::collections::HashMap;
use std::{fs, io};
/// Legacy
#[warn(dead_code)]
pub fn load_file() -> Option<String> {
    fs::read_to_string("translation.json").ok()
}
/// Legacy
#[warn(dead_code)]
pub fn load_line(i: usize) {
    let content: String = load_file().unwrap_or_default();
    let pieces: Vec<&str> = content.split('\n').collect();
    let mut pieces_new: Vec<&str> = Vec::new();
    for index in pieces.iter().enumerate() {
        if !(index.0 < i + 2 && index.0 > i - 2) {
            pieces_new.push(index.1);
        }
    }
    drop(pieces);
}
/// Loads titles from .srt
/// Completely parsed.
pub fn load_to_vec(file_name: String) -> Vec<String> {
    // Loads all rows to Vector
    let content = fs::read_to_string(file_name).unwrap();

    let subtitles: Vec<String> = content
        .split("\n\n")
        .map(|s| s.to_string())
        .map(parser::filter_numbers)
        .map(parser::filter_dates)
        .filter(|s| !s.is_empty())
        .collect();
    subtitles
}
/// Loads hashmap from translation.json
pub fn load_map_from_file() -> HashMap<String, String> {
    HashMap::new()
}
/// Saves titles to .srt format
pub fn save_final(_map: HashMap<String, String>, _content: Vec<String>) -> () {}
/// Recieves input from user for titles
pub fn get_input(map: HashMap<String, String>, context: Vec<String>, index: usize) -> String {
    if map.contains_key(&context[index]) {
        return map[&context[index]].clone();
    }
    let not_translated_lines: Vec<String> = parser::get_five_lines(context.clone(), index);
    let translated_lines: Vec<String> =
        parser::get_translated_lines(not_translated_lines.clone(), map.clone());
    for i in 0..4 {
        println!(
            "{}. {}: {}",
            i, not_translated_lines[i], translated_lines[i]
        );
    }
    println!("Enter a translation.");
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input
}
