use std::collections::HashMap;
use std::fs;
/// Legacy
pub fn load_file() -> String {
    let content: String = fs::read_to_string("translation.json")?;
    content
}
/// Legacy
pub fn load_line(i: usize) {
    let content: String = load_file();
    let mut pieces: Vec<String> = content.split('\n').collect();
    for (index, item) in pieces.iter().enumerate() {
        if !(index < i + 2 && index > i - 2) {
            pieces.remove(index);
        }
    }
    pieces;
}
/// Loads titles from .srt
pub fn load_to_vec() -> Vec<String> {

}
/// Loads hashmap from translation.json
pub fn load_map_from_file() -> HashMap<String, String> {
    HashMap::new()
}
/// Saves titles to .srt format
pub fn save_final(map: HashMap<String, String>, content: Vec<String>) -> () {

}
/// Recieves input from user for titles
pub fn get_input(map: HashMap<String, String>, context: Vec<String>, index: usize) ->String {
    String::new()
}
