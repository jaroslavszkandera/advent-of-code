use std::collections::HashMap;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/26_01.txt"))
        .expect("Input data should already be present in the 'inputs' folder");
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for s in input.split_whitespace() {
        *counts.entry(s.parse()?).or_default() += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|&(num, count)| (count, num));

    let part_1: u32 = sorted[sorted.len().saturating_sub(3)..]
        .iter()
        .map(|&(num, _)| num)
        .product();
    let part_2: u32 = sorted.iter().take(3).map(|&(num, _)| num).product();
    println!("Part 1:\n{:?}\nPart 2:\n{:?}", part_1, part_2);
    Ok(())
}
