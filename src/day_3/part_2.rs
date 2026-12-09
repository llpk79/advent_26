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

fn is_valid_point(x: usize, y: usize, map: &Map) -> bool {
    (x < map.data.len()) && (y < map.data[0].len())
}

fn is_square(map: &Map, point: (usize, usize), square_size: usize) -> usize {
    let (x, y) = point;
    for i in [0, square_size] {
        for j in [0, square_size] {
            if !is_valid_point(x + i, y + j, map) {
                return 0;
            }
            if map.data[x + i][y + j] != '#' {
                return 0;
            }
        }
    }
    1
}

fn is_offset_square(map: &Map, point: (usize, usize), square_size: usize) -> usize {
    let (x, y) = point;
    let mut count = 0;
    let edge = map.data.len() - 1;
    if square_size < 2 {
        return 0;
    };
    for dy in 1..square_size {
        let dx = square_size - dy;
        let (x2, y2) = (x + dy, y + dx);
        if x2 > edge || y2 > edge || dy > y2 {
            continue;
        }
        let (x3, y3) = (x2 + dx, y2 - dy);
        if dy > x3 || dx > y3 || y3 > edge || x3 > edge {
            continue;
        }
        let (x4, y4) = (x3 - dy, y3 - dx);
        if y4 > edge || x4 > edge {
            continue;
        }
        if (map.data[x2][y2] == '#') && (map.data[x3][y3] == '#') && (map.data[x4][y4] == '#') {
            count += 1;
        }
    }
    count
}

fn solve(input: String) -> usize {
    let map = Map::from_str(&input).unwrap();
    let num_rows = map.data.len();
    let num_cols = map.data[0].len();
    let mut answer = 0;
    for i in 0..num_rows {
        for j in 0..num_cols {
            if map.data[i][j] == '#' {
                for square_size in 1..num_rows {
                    answer += is_square(&map, (i, j), square_size);
                    answer += is_offset_square(&map, (i, j), square_size);
                }
            }
        }
    }
    answer
}

pub fn part_2() {
    let input = read_to_string("src/day_3/input.txt").unwrap();
    let answer = solve(input);
    println!("answer {answer}")
}
