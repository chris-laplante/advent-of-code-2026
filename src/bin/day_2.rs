use ndarray::{Array, IxDyn};

fn main() {
    let input = include_str!("../../resources/day_2/input.txt");
    let lines: Vec<String> = input.lines().map(String::from).collect();
    let line_length = lines.first().unwrap().len();

    let chars: Vec<char> = lines.iter().flat_map(|line| line.chars()).collect();
    let array = Array::from_shape_vec(IxDyn(&[lines.len(), line_length]), chars);

    dbg!(array).unwrap();
}
