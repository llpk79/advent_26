use std::collections::{BinaryHeap, HashMap};
use std::fs::read_to_string;

fn dist_to_next(target: &char, start: char, track: &[char]) -> usize {
    let mut index = 0;
    loop {
        if track[index] == start {
            break;
        }
        index += 1;
    }
    let mut distance = 0;
    loop {
        if track[index] == *target {
            if distance == 0 {
                return 6;
            }
            return distance;
        }
        distance += 1;
        index += 1;
    }
}

fn solve(input: String) -> usize {
    let track: Vec<char> = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv"
        .chars()
        .collect();
    let mut freqs = HashMap::new();
    for char in input.trim().chars() {
        *freqs.entry(char).or_insert(0) += 1;
    }
    println!("{:?}", freqs);
    let mut ans = 0;
    let mut instructions = freqs.keys().collect::<Vec<_>>();
    let mut start = 'r';
    while instructions.len() > 0 {
        let mut priority: BinaryHeap<(usize, &char)> = BinaryHeap::new();
        for instruction in &instructions {
            let dist = dist_to_next(instruction, start, &track);
            priority.push((dist, instruction));
        }
        let (first, inst) = priority.pop().unwrap();
        ans += (first + ((freqs.get(&inst).unwrap_or(&0)) - 1) * 6) as usize;
        let pos = instructions.iter().position(|c| *c == inst).unwrap();
        instructions.remove(pos);
        start = *inst;
    }
    ans
}

pub fn part_2() {
    let input = read_to_string("src/day_2/input.txt").unwrap();
    println!("{}", solve(input));
}
