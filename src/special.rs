use std::io;
/// Check if command typed is speacil
/// Supported: `\\jump' -> ask once more for line jumps on that line and skips (status 2)
/// `\\save' -> saves and exit program (status 1)
pub fn check_if_is_special() -> usize {
    let mut a = String::new();
    io::stdin()
        .read_line(&mut a)
        .expect("Failed to read input, enter a number");
    a = a.trim().to_string();
    if a.starts_with('#') {
        if a == "#jump" {
            return 2;
        } else if a == "#save" {
            return 1;
        }
    }
    0
}
pub fn handle_jump() -> usize {
    let mut input: String = String::new();
    std::println!("Enter a number that you want to jump to");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input, enter a number");
    let number: usize = input.trim().parse().expect("Invalid integer");
    number
}
