use std::{collections::HashSet, fs};

fn num_of_tree_squares(map: &str) -> u32 {
    let grid: Vec<Vec<char>> = map
        .split_whitespace()
        .map(|line| line.chars().collect())
        .collect();
    let tree_char = '#';
    let mut tree_cnt = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == tree_char {
                for (next_x_diff, next_cell) in row[x + 1..].iter().enumerate() {
                    let next_x_diff = next_x_diff + 1;
                    if next_cell == &tree_char {
                        if let Some(bottom_row) = grid.get(y + next_x_diff) {
                            if bottom_row.get(x) == Some(&tree_char)
                                && bottom_row.get(x + next_x_diff) == Some(&tree_char)
                            {
                                tree_cnt += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    tree_cnt
}

fn num_of_tree_squares_rotated(map: &str) -> u32 {
    let grid: Vec<Vec<char>> = map
        .split_whitespace()
        .map(|line| line.chars().collect())
        .collect();
    let height = grid.len() as isize;
    let width = grid[0].len() as isize;

    let mut trees = Vec::new();
    let mut tree_set = HashSet::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == '#' {
                let pt = (x as isize, y as isize);
                trees.push(pt);
                tree_set.insert(pt);
            }
        }
    }

    let mut unique_squares = HashSet::new();

    for i in 0..trees.len() {
        let (x1, y1) = trees[i];
        for j in (i + 1)..trees.len() {
            let (x2, y2) = trees[j];
            let dx = x2 - x1;
            let dy = y2 - y1;

            for (perp_x, perp_y) in [(-dy, dx), (dy, -dx)] {
                let x3 = x1 + perp_x;
                let y3 = y1 + perp_y;
                let x4 = x2 + perp_x;
                let y4 = y2 + perp_y;

                let in_grid_bounds =
                    |x: isize, y: isize| x >= 0 && x < width && y >= 0 && y < height;
                if in_grid_bounds(x3, y3)
                    && in_grid_bounds(x4, y4)
                    && tree_set.contains(&(x3, y3))
                    && tree_set.contains(&(x4, y4))
                {
                    let mut corners = [(x1, y1), (x2, y2), (x3, y3), (x4, y4)];
                    corners.sort_unstable();
                    unique_squares.insert(corners);
                }
            }
        }
    }

    unique_squares.len() as u32
}

fn main() -> Result<(), Box<dyn std::error::Error + 'static>> {
    let input = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/26_03.txt"))
        .expect("Input data should already be present in the 'inputs' folder");
    let res = num_of_tree_squares(&input);
    println!("Not rotated:\n{:?}", res);
    let res = num_of_tree_squares_rotated(&input);
    println!("Rotated:\n{:?}", res);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn num_of_tree_squares_tests() {
        assert_eq!(
            num_of_tree_squares(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            num_of_tree_squares(
                "#####
#####
#####
#####
#####"
            ),
            30
        )
    }

    #[test]
    fn num_of_tree_squares_rotated_tests() {
        assert_eq!(
            num_of_tree_squares_rotated(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
        assert_eq!(
            num_of_tree_squares_rotated(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
        assert_eq!(
            num_of_tree_squares_rotated(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
        assert_eq!(
            num_of_tree_squares_rotated(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
