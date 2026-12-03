fn main() {
    let str = String::from("first");
    let mut chars = str.chars();

    // get first element
    match chars.nth(0) {
        None => (),
        Some(c) => {
            if c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u' {
                println!("{str}-hay")
            } else {
                let rest = chars.as_str(); // returns the remaining slice after the first character
                println!("{rest}-{c}ay")
            }
        }
    }
}