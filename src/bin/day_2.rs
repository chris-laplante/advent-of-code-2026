use std::collections::HashMap;

fn main() {
    let program = include_str!("../../resources/day_2/input.txt");

    let total_distance1 = calculate_distance(program);

    let program = rearrange_program(program);
    let total_distance2 = calculate_distance(program);

    eprintln!("total distance: {total_distance1}");
    eprintln!("optimal total distance: {total_distance2}");
}

fn rearrange_program<P: AsRef<str>>(program: P) -> String {
    let mut count_by_letter: HashMap<char, usize> = HashMap::new();
    for c in program.as_ref().chars() {
        *count_by_letter.entry(c).or_default() += 1;
    }

    let new_order = "rvbgyo";

    let mut new_program = String::new();
    for c in new_order.chars() {
        if let Some(count) = count_by_letter.get(&c) {
            new_program += &c.to_string().repeat(*count);
        }
    }

    new_program
}

fn calculate_distance<P: AsRef<str>>(program: P) -> usize {
    let program = program.as_ref().chars();
    let mut total_distance = 0;

    let mut waypoints = "roygbv".chars().cycle().enumerate().peekable();

    for next in program {
        eprintln!();
        eprintln!("looking for {next}");

        let mut waypoints_copy = waypoints.clone();

        // Ensure we look for a character at a position beyond cursor
        let current_pos = waypoints_copy.peek().unwrap().0;
        let p = waypoints_copy
            .position(|(pos, c)| c == next && pos != current_pos)
            .unwrap();

        waypoints.nth(p - 1);

        dbg!(waypoints.peek().unwrap());
        dbg!(p);

        total_distance += p;
    }

    total_distance
}
