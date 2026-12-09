use std::fs;

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/26_04.txt"))
        .expect("Input data should already be present in the 'inputs' folder");
    let mut minimum_instructions_cnt = 0;
    for barcode in input.split_whitespace() {
        println!("{:?}", barcode);
        minimum_instructions_cnt += min_instructions_per_barcode(barcode).len();
    }
    println!("Part 1");
    println!("{:?}", minimum_instructions_cnt);
    println!("Part 2");
    println!(
        "{:?}",
        min_instructions_per_barcode(
            &input
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
        )
        .len()
    );
}

fn min_instructions_per_barcode(barcode: &str) -> String {
    let miss_char = '?';
    if barcode == miss_char.to_string().repeat(barcode.len()) {
        return 'r'.to_string();
    }
    for modulo in 1..=barcode.len() {
        let mut instructions = vec!['#'; barcode.len()];
        let mut repaired_barcode: Vec<char> = barcode.chars().collect();
        for (i, c) in barcode.chars().enumerate() {
            if c != miss_char {
                instructions[i % modulo] = c;
            }
        }
        for (i, c) in barcode.chars().enumerate() {
            if c == miss_char {
                repaired_barcode[i] = instructions[i % modulo];
            }
        }
        // println!(
        //     "{:?} {:?}",
        //     instructions[..modulo].to_vec(),
        //     repaired_barcode
        // );
        if repaired_barcode
            == (0..barcode.len())
                .map(|i| instructions[i % modulo])
                .collect::<Vec<char>>()
        {
            return instructions[..modulo].iter().collect();
        }
    }
    return "r".to_string();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimum_instructions_tests() {
        assert_eq!(min_instructions_per_barcode("?rv"), "vr");
        assert_eq!(min_instructions_per_barcode("o??v???y"), "o#yv#");
        assert_eq!(min_instructions_per_barcode("??bg?v??"), "#vbg");
        assert_eq!(min_instructions_per_barcode("??b?????"), "b");
        assert_eq!(min_instructions_per_barcode("???"), "r");
        assert_eq!(min_instructions_per_barcode("abc"), "abc");
        assert_eq!(min_instructions_per_barcode("??c"), "c");
    }
}
