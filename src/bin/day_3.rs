use ndarray::{Array, IxDyn};

fn main() {
    let input = include_str!("../../resources/day_3/input.txt");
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
    let mut rotated_count = 0;

    // find top-left edges of squares
    for row in 0..size {
        for col in 0..size {
            let c = array[[row, col]];
            if c == '#' {
                count += check_for_square(row, col, &array, false);
                rotated_count += check_for_square(row, col, &array, true);
            }
        }
    }

    eprintln!("count: {count}");
    eprintln!("rotated count: {rotated_count}");
}

fn check_for_square(row: usize, col: usize, array: &Array<char, IxDyn>, rotate: bool) -> usize {
    eprintln!("check for square at ({}, {})", row, col);
    let shape = array.shape();
    let size = shape[0];
    let mut count = 0;

    let row_bound = if rotate {
        size - 1
    } else {
        row
    };

    // find right edges
    for row2 in row..=row_bound {
        for col2 in col+1..size {
            if array.get([row2, col2]) == Some(&'#') {
                eprintln!("right point at row {}, col {}", row2, col2);

                let drow = row as isize - row2 as isize;
                let dcol = col as isize - col2 as isize;
                dbg!(drow, dcol);

                // check other points
                let bottom_left = ((row as isize - dcol) as usize, ((col as isize) + drow) as usize);
                dbg!(bottom_left);
                if array.get([bottom_left.0, bottom_left.1]) != Some(&'#') {
                    continue;
                }

                let bottom_right = ((row2 as isize - dcol) as usize, ((col2 as isize) + drow) as usize);
                if array.get([bottom_right.0, bottom_right.1]) != Some(&'#') {
                    continue;
                }

                count += 1;
            }
        }
    }

    count
}