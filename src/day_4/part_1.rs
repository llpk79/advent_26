use std::collections::HashSet;
use std::fs::read_to_string;
use itertools::Itertools;

fn repeater(base: &str, length: usize) -> String {
    if base.len() == length {return base.to_string();}
    let mut output = String::new();
    while output.len() < length {
        output.push_str(base);
    }
    output[..length].to_string()
}

fn is_match(base: &str, comp: &str) -> bool {
    let base_chars: Vec<(usize, char)> = base
        .chars()
        .enumerate()
        .filter_map(|t| if t.1 != '?' { Some(t) } else { None })
        .collect();
    let comp_vec: Vec<char> = comp.chars().collect();
    for (i, char_) in base_chars {
        if comp_vec[i] != char_ {
            return false;
        }
    }
    true
}

fn check_guess(guess_vec: Vec<&char>, length: usize, code: &str) -> bool {
    let guess: String = guess_vec.iter().map(|c| **c).collect();
    let comp_repeated = repeater(&guess, length);
    if is_match(code, comp_repeated.as_str()) {
        // println!("matched: {}", guess);
        return true
    };
    false
}

fn solve(code: &str) -> usize {
    let length = code.len();
    // println!("length: {}", length);
    let code_chars: HashSet<char> = code.chars().filter(|c| *c != '?').collect();
    // println!("{:?}", code_chars);
    // if !code.contains('?') { return length }
    if code_chars.len() == 1 || code_chars.is_empty() { return 1}
    let mut guess_len = 2;
    while guess_len <= length {
        // println!("len: {}", guess_len);
        let code_char_vec: Vec<char>;
        let code_vec: Vec<char> = code_chars.iter().map(|c| *c).collect();
        if guess_len > code_chars.len() {
            let repeats = (guess_len / code_chars.len()) + 1;
            code_char_vec = code_vec.repeat(repeats).into_iter().collect();
        }
        else {
            code_char_vec = code_vec.clone();
        }
        for guess_vec in code_char_vec.iter().permutations(guess_len) {
            match check_guess(guess_vec, length, &code) {
                true => return guess_len,
                false => continue,
            };
        }
        guess_len += 1;
    }
    println!("oh shit {code}");
    length
}
pub fn part_1() {
    let input = read_to_string("src/day_4/example.txt").unwrap();
    let mut ans = 0;
    for line in input.lines() {
        // println!("line: {}", line);
        ans += solve(line);
    }
    println!("{}", ans);
}

// 7091 too low
// 7336 too low
// 8147 too high

// can ?s on the end be ignored?