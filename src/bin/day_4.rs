use std::str::FromStr;
use sliding_windows::{IterExt, Storage};

fn main() {
    let data = include_str!("../../resources/day_4/test.txt");

    for line in data.lines() {
        accept(line, "rgb");
        break;
    }
}

fn accept<I: AsRef<str>, P: AsRef<str>>(input: I, program: P) -> bool {
    let input = input.as_ref();
    let program = program.as_ref();

    let mut storage = Storage::new(input.len());

    let program_chars = program.chars().cycle();
    for window in program_chars.sliding_windows(&mut storage) {
        dbg!(window.iter().collect::<String>());
    }

    false
}

fn cost<P: AsRef<str>>(program: P) -> usize {
    program.as_ref().len()
}
