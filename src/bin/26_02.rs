use std::fs;

fn calc_dist(program: &str) -> u32 {
    let mut instruction_ring = "roygbv".chars().cycle();
    instruction_ring.next().unwrap(); // start the iterator
    let mut total_dist = 0;
    for i in program.chars() {
        let mut instruction_dist = 0;
        loop {
            let curr_instruction = instruction_ring.next().unwrap();
            // println!("{:?} {:?}", i, curr_instruction);
            instruction_dist += 1;
            if i == curr_instruction {
                break;
            }
        }
        total_dist += instruction_dist;
        // println!("{:?}", instruction_dist);
    }
    total_dist
}

fn rearrange(program: &str) -> u32 {
    let order = "rvbgyo";
    let mut sorted_program: Vec<char> = program.chars().collect();
    sorted_program.sort_by_key(|c| order.find(*c));
    let new_program: String = sorted_program.into_iter().collect();
    // println!("{:?}", new_program);
    calc_dist(&new_program)
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/26_02.txt"))
        .expect("Input data should already be present in the 'inputs' folder");
    let total_dist = calc_dist(&input.trim());
    println!("Program distance:\n{:?}", total_dist);
    let total_dist = rearrange(&input.trim());
    println!("Program distance rearranged:\n{:?}", total_dist);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_dist_tests() {
        assert_eq!(calc_dist("roygbv"), 11);
        assert_eq!(calc_dist("vbgyor"), 30);
        assert_eq!(calc_dist("vvvvvv"), 35);
    }

    #[test]
    fn rearrange_tests() {
        assert_eq!(rearrange("vrvbvg"), 33);
        assert_eq!(rearrange("groovyyoyo"), 55);
        assert_eq!(rearrange("roygbvroygbvroygbv"), 103);
    }
}
