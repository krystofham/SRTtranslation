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
        // .map(parser::filter_numbers)
        // .map(parser::filter_dates)
        .filter(|s| !s.is_empty())
        .collect();
    subtitles
}
/// Loads hashmap from file_name
pub fn load_map_from_file(file_name: String) -> HashMap<String, String> {
    let content = match fs::read_to_string(file_name) {
        Ok(c) => c,
        Err(_) => return HashMap::new(),
    };
    let mut map = HashMap::new();
    // Expecting JSON file with { "key": "value", ... }
    match serde_json::from_str::<HashMap<String, String>>(&content) {
        Ok(parsed) => map = parsed,
        Err(_) => (),
    }
    map
}

/// Saves titles to .srt format

pub fn save_final(
    map: HashMap<String, String>,
    translation_file_new: String,
    former_srt_source: String,
) {
    // Načtení původního SRT souboru
    let content =
        std::fs::read_to_string(&former_srt_source).expect("Failed to read source SRT file");

    let blocks: Vec<&str> = content
        .split("\n\n")
        .filter(|block| !block.trim().is_empty())
        .collect();

    let mut output = String::new();

    for block in blocks {
        let lines: Vec<&str> = block.lines().collect();

        if lines.len() < 3 {
            output.push_str(block);
            output.push_str("\n\n");
            continue;
        }

        // Hledáme překlad podle celého původního bloku
        if let Some(translated_text) = map.get(block) {
            output.push_str(lines[0]);
            output.push('\n');

            output.push_str(lines[1]);
            output.push('\n');

            output.push_str(translated_text);
        } else {
            // Bez překladu ponecháme původní blok
            output.push_str(block);
        }

        output.push_str("\n\n");
    }

    std::fs::write(&translation_file_new, output).expect("Failed to save translated SRT file");
    std::process::exit(0);
}

/// Recieves input from user for titles
pub fn get_input(map: HashMap<String, String>, context: Vec<String>, index: usize) -> String {
    if map.contains_key(&context[index]) {
        return map[&context[index]].clone();
    }
    let not_translated_lines: Vec<String> = parser::get_five_lines(context.clone(), index);
    let translated_lines: Vec<String> =
        parser::get_translated_lines(not_translated_lines.clone(), map.clone());
    for i in 0..5 {
        println!(
            "{}. {}: {}",
            i, not_translated_lines[i], translated_lines[i]
        );
    }
    println!("");
    println!("Enter a translation.");
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}
pub fn get_info() -> (String, String) {
    println!("Enter a source of translation file. If doesn't exist, enter anything");
    let mut source_of_translation_file: String = String::new();
    io::stdin()
        .read_line(&mut source_of_translation_file)
        .unwrap();
    println!("Enter a source of lyrics file.");
    let mut source_of_lyrics_file: String = String::new();
    io::stdin().read_line(&mut source_of_lyrics_file).unwrap();
    (
        source_of_translation_file.trim().to_string(),
        source_of_lyrics_file.trim().to_string(),
    )
}
