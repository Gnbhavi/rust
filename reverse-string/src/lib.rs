pub fn reverse(input: &str) -> String {

    // todo!("Write a function to reverse {input}");
    input.to_string().chars().rev().collect::<String>()

}
