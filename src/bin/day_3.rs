use ndarray::{Array, IxDyn};

fn main() {
    let input = include_str!("../../resources/day_3/example1.txt");
    let lines: Vec<String> = input.lines().map(String::from).collect();
    let line_length = lines.first().unwrap().len();

    let chars: Vec<char> = lines.iter().flat_map(|line| line.chars()).collect();
    let array = Array::from_shape_vec(IxDyn(&[lines.len(), line_length]), chars).unwrap();
    // each element is [row, column]
    let shape = array.shape();
    assert_eq!(shape[0], shape[1], "not square");
    let size = shape[0];

    dbg!(&array);

    let mut count = 0;
    // find top-left edges of squares
    for row in 0..size {
        for col in 0..size {
            let c = array[[row, col]];
            if c == '#' {
                count += check_for_square(row, col, &array);
            }
        }
    }

    eprintln!("count: {count}");
}

fn check_for_square(row: usize, col: usize, array: &Array<char, IxDyn>) -> usize {
    eprintln!("check for square at ({}, {})", row, col);
    let shape = array.shape();
    let size = shape[0];
    let mut count = 0;

    // find right edges
    for col2 in col+1..size {
        if array[[row, col2]] == '#' {
            eprintln!("right point at row {}, col {}", row, col2);
            let edge_length = col2 - col;
            dbg!(edge_length);

            // check other points
            let bottom_left = (row + edge_length, col);
            if array.get([bottom_left.0, bottom_left.1]) != Some(&'#') {
                continue;
            }

            let bottom_right = (row + edge_length, col2);
            if array.get([bottom_right.0, bottom_right.1]) != Some(&'#') {
                continue;
            }

            count += 1;
        }
    }

    count
}