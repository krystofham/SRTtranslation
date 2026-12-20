use std::collections::HashMap;
use std::fs;
/// Legacy
pub fn load_file() -> Option<String> {
    fs::read_to_string("translation.json").ok()
}
/// Legacy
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
pub fn load_to_vec() -> Vec<String> {
    Vec::new()
}
/// Loads hashmap from translation.json
pub fn load_map_from_file() -> HashMap<String, String> {
    HashMap::new()
}
/// Saves titles to .srt format
pub fn save_final(_map: HashMap<String, String>, _content: Vec<String>) -> () {

}
/// Recieves input from user for titles
pub fn get_input(_map: HashMap<String, String>, _context: Vec<String>, _index: usize) ->String {
    String::new()
}
