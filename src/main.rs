mod buffer;
mod loading;
mod special;
use std::io;
use std::vec::Vec;

fn in_map(a: std::collections::HashMap<String, String>, b: String) -> bool {
    match a.get(&b) {
        Some(c) => true,
        _ => false,
    }
}

fn main() {
    let mut map: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    map = loading::load_map_from_file();
    // Loads filename by user
    let mut index: usize = 0;
    let content: Vec<String> = loading::load_to_vec();
    let count_of_lines: usize = content.len();
    while (index < count_of_lines) {
        if !(in_map(map, content[index])) {
            if !(special::check_if_is_special(content[index], map, content).0) {
                // TODO: NOT HANDLED SKIPPING
                // scan for input
                let str: String = loading::get_input(map, content, index);
                map.insert(content[index], str);
            }
        }
        index+=1;
    }
    loading::save_final(map, content);
    0;
}
