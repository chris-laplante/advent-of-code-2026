use std::collections::BTreeMap;
use std::str::FromStr;

fn main() {
    let mut count: BTreeMap<u32, u32> = BTreeMap::new();

    let data = include_str!("../../resources/day_1/input.txt");

    let values = data.lines().map(|line| u32::from_str(line).unwrap());

    for value in values {
        *count.entry(value).or_default() += 1;
    }

    let mut v = count.into_iter().collect::<Vec<_>>();
    v.sort_by(|a, b| a.1.cmp(&b.1).reverse());

    let top_three = v
        .iter()
        .take(3)
        .inspect(|item| {
            dbg!(item);
        })
        .fold(1, |a, b| a * b.0);

    dbg!(top_three);

    let bottom_three = v
        .iter()
        .rev()
        .take(3)
        .inspect(|item| {
            dbg!(item);
        })
        .fold(1, |a, b| a * b.0);

    dbg!(bottom_three);
}
