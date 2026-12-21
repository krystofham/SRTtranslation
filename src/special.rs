use std::io;
/// Check if command typed is speacil
/// Supported: `\\jump' -> ask once more for line jumps on that line and skips
/// `\\save' -> saves and exit program
pub fn check_if_is_special(
    a: String,
    map: std::collections::HashMap<String, String>,
    content: Vec<String>,
) -> (bool, usize) {
    if a.starts_with('\\') {
        let mut i: usize = 0;
        if a == "\\jump" {
            i = handle_jump();
        } else if a == "\\save" {
            crate::loading::save_final(map, content);
            std::process::exit(0);
        }
        return (true, i);
    }
    (false, 0)
}
fn handle_jump() -> usize {
    let mut input: String = String::new();
    std::println!("Enter a number that you want to jump to");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input, enter a number");
    let number: usize = input.trim().parse().expect("Invalid integer");
    number
}
