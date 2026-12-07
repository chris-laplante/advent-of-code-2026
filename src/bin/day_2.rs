fn main() {
    //let program = include_str!("../../resources/day_2/input.txt").chars();
    let program = "obbvb".chars();
    let mut total_distance = 0;

    let mut waypoints = "roygbv".chars().cycle().peekable();

    dbg!(waypoints.peek().unwrap());

    for next in program {
        eprintln!();
        eprintln!("looking for {next}");

        let mut p: usize = 0;

        // If already on the target character, force advance otherwise we would get 0.
        if waypoints.peek().unwrap() == &next {
            // force advance
            waypoints.next().unwrap();
            p += 1;
        }

        let mut waypoints_copy = waypoints.clone();
        let pos = waypoints_copy.position(|c| c == next).unwrap();
        p += pos;

        for _ in 0..pos {
            waypoints.next().unwrap();
        }

        dbg!(waypoints.peek().unwrap());
        dbg!(p);

        total_distance += p;
    }

    eprintln!("total distance: {total_distance}");

    // for next_waypoint in program {
    //     waypoints = Box::new(waypoints.skip_while(move |c| *c != next_waypoint));
    // }
}
