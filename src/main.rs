mod buffer;
mod loading;
mod special;
use std::vec::Vec;
//TODO -- PASSING BY REFERENCE
fn in_map(a: &std::collections::HashMap<String, String>, b: &str) -> bool {
    a.contains_key(b)
}

fn main() {
    let mut map: std::collections::HashMap<String, String> = loading::load_map_from_file();
    // Loads filename by user
    let mut index: usize = 0;
    let content: Vec<String> = loading::load_to_vec();
    let count_of_lines: usize = content.len();
    while index < count_of_lines {
        if !(map.contains_key(&content[index])) {
            let value: (bool, usize) = special::check_if_is_special(
                <String as Clone>::clone(&content[index]),
                map.clone(),
                content.clone(),
            );
            if !value.0 {
                // TODO: NOT HANDLED SKIPPING
                // scan for input
                let str: String = loading::get_input(map.clone(), content.clone(), index);
                map.insert(<String as Clone>::clone(&content[index]), str);
            }
        }
        index += 1;
    }
    loading::save_final(map.clone(), content);
}
