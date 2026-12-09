use std::fs::read_to_string;
use std::str::FromStr;

#[derive(Debug, Clone)]
struct Map {
    data: Vec<Vec<char>>,
}

impl FromStr for Map {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut data = Vec::new();
        for line in s.lines() {
            let row: Vec<char> = line.chars().collect();
            data.push(row);
        }
        Ok(Map { data })
    }
}

fn is_square(point: (usize, usize), square_size: usize, map: &Map) -> bool {
    let (x, y) = point;
    for i in [0, square_size] {
        for j in [0, square_size] {
            if map.data[x + i][y + j] != '#' {
                return false;
            }
        }
    }
    true
}

fn solve(input: String) -> usize {
    let map = Map::from_str(&input).unwrap();
    let num_rows = map.data.len();
    let num_cols = map.data[0].len();
    let mut answer = 0;
    for i in 0..num_rows {
        for j in 0..num_cols {
            if map.data[i][j] == '#' {
                for x in 1..num_rows {
                    if (i + x < num_rows) && (j + x < num_cols) {
                        match is_square((i, j), x, &map) {
                            true => answer += 1,
                            false => continue,
                        }
                    }
                }
            }
        }
    }
    answer
}

pub fn part_1() {
    let input = read_to_string("src/day_3/input.txt").unwrap();
    let answer = solve(input);
    println!("answer {answer}")
}
