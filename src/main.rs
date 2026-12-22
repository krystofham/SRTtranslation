mod loading;
mod parser;
mod special;
use std::vec::Vec;

use crate::{loading::save_final, special::handle_jump};
/// Main loop of the file
fn main() {
    let name_of_translation_file: &str = "translation.srt";
    let (source_of_translation_file, source_of_lyrics_file) = loading::get_info();
    special::print_initial_info();
    let mut map: std::collections::HashMap<String, String> =
        loading::load_map_from_file(source_of_translation_file.clone());
    // TODO: Loads filename by user
    let mut index: usize = 0;
    let content: Vec<String> = loading::load_to_vec(source_of_lyrics_file.clone());
    let count_of_lines: usize = content.len();
    while index < count_of_lines {
        if !(map.contains_key(&content[index])) {
            let status_code: usize = special::check_if_is_special();
            if status_code == 0 {
                // scan for input
                let str: String = loading::get_input(&map, &content, index, &content[index]);
                if !str.is_empty() {
                    map.insert(<String as Clone>::clone(&content[index]), str);
                }
            } else if status_code == 1 {
                println!("Detected save");
                // SAVE
                save_final(
                    &map,
                    String::from(name_of_translation_file),
                    source_of_lyrics_file.clone(),
                );
            } else if status_code == 2 {
                println!("detected jump");
                // jump
                let line: usize = handle_jump();
                index = line - 1;
            } else if status_code == 3 || index % 10 == 0 {
                println!("Detected build");
                loading::save_json(&map, String::from("translation.json"));
            }
        }
        index += 1;
    }
    loading::save_final(
        &map.clone(),
        String::from(name_of_translation_file),
        source_of_lyrics_file.clone(),
    );
}
