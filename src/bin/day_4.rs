fn main() {
    let data = include_str!("../../resources/day_4/test.txt");

    for line in data.lines() {
        let accepted = accept(line, "vr");
        dbg!(accepted);
    }
}

fn accept<I: AsRef<str>, P: AsRef<str>>(input: I, program: P) -> bool {
    let input = input.as_ref();
    assert!(!input.is_empty());
    let program = program.as_ref();
    assert!(!program.is_empty());

    // cycle program
    let program_chars = program.chars().cycle();

    input.chars().zip(program_chars).all(|(a, b)| a == b || a == '?')
}

fn cost<P: AsRef<str>>(program: P) -> usize {
    program.as_ref().len()
}
