use std::collections::HashSet;
use std::fs;
use std::time::Instant;

fn main() {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/26_05.txt"))
        .expect("Input data should already be present in the 'inputs' folder");
    let parsed_input = input.split_whitespace().collect::<Vec<&str>>();
    let buttons = parsed_input
        .iter()
        .map(|btn| btn.strip_circumfix("[", "]").unwrap())
        .collect::<Vec<&str>>();
    // dbg!(&buttons);

    let t = Instant::now();
    println!(
        "{} in {:?}",
        three_unique_nums_sum(&buttons, 3),
        t.elapsed()
    );

    let t = Instant::now();
    dbg!(buttons.len());
    println!("{} in {:?}", any_unique_nums_sum(&buttons), t.elapsed());
}

fn three_unique_nums_sum(buttons: &[&str], presses: usize) -> u32 {
    let mut nums: HashSet<u32> = HashSet::from([0]);
    for _ in 0..presses {
        nums = nums
            .iter()
            .flat_map(|&v| buttons.iter().map(move |b| button_press(v, b)))
            .collect();
    }
    nums.iter().sum()
}

fn any_unique_nums_sum(buttons: &[&str]) -> u32 {
    let mut nums: HashSet<u32> = HashSet::from([0]);
    let mut new_nums = vec![0];
    while let Some(n) = new_nums.pop() {
        for b in buttons {
            let next = button_press(n, b);
            if next <= 9999 && nums.insert(next) {
                new_nums.push(next);
            }
        }
    }
    nums.iter().sum()
}

fn button_press(num: u32, button: &str) -> u32 {
    // append [A]
    if let Ok(append_num) = button.parse::<u32>() {
        return num * 10 + append_num;
    }

    // multiply [*A]
    if button.contains("*")
        && let Ok(multiply_num) = button[1..].parse::<u32>()
    {
        return num * multiply_num;
    }

    // multiply [/A]
    if button.contains("/")
        && let Ok(divide_num) = button[1..].parse::<u32>()
    {
        return num / divide_num;
    }

    // replace [A->B]
    if button.contains("->")
        && let Ok(replaced_num) = button[..1].parse::<u32>()
        && let Ok(replacement_num) = button[3..].parse::<u32>()
    {
        return num
            .to_string()
            .replace(&replaced_num.to_string(), &replacement_num.to_string())
            .parse()
            .unwrap_or(num);
    }

    // to oct
    if button.contains("oct") {
        return format!("{:o}", num).parse().unwrap_or(666);
    }
    // to bksp
    if button.contains("bksp") {
        return num / 10;
    }

    // fail to parse
    return 666;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_num_test() {
        assert_eq!(button_press(0, "1"), 1);
        assert_eq!(button_press(1, "2"), 12);
        assert_eq!(button_press(12, "3"), 123);
    }

    #[test]
    fn multiply_test() {
        assert_eq!(button_press(0, "*2"), 0);
        assert_eq!(button_press(1, "*2"), 2);
        assert_eq!(button_press(12, "*3"), 36);
    }

    #[test]
    fn divide_test() {
        assert_eq!(button_press(0, "/7"), 0);
        assert_eq!(button_press(16, "/7"), 2);
        assert_eq!(button_press(118, "/7"), 16);
    }

    #[test]
    fn replace_test() {
        assert_eq!(button_press(101, "1->8"), 808);
        assert_eq!(button_press(1, "1->8"), 8);
        assert_eq!(button_press(0, "1->8"), 0);
    }

    #[test]
    fn oct_test() {
        assert_eq!(button_press(123, "oct"), 173);
        assert_eq!(button_press(173, "oct"), 255);
    }

    #[test]
    fn bksp_test() {
        assert_eq!(button_press(26, "bksp"), 2);
        assert_eq!(button_press(2, "bksp"), 0);
        assert_eq!(button_press(0, "bksp"), 0);
    }
}
