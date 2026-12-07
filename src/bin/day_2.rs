fn main() {
    let program = include_str!("../../resources/day_2/input.txt").chars();
    //let program = "obbvb".chars();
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

    eprintln!("total distance: {total_distance}");
}
