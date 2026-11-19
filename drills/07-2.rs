fn main() {
    let text = String::from("ёж🦀");
    println!("{}", text.len());
    println!("{}", text.chars().count());
    println!("{}", &text[..2]);
}
