#![allow(dead_code)]

use crate::utils::import;
use import::import_chars;
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::panic::panic_any;

pub fn solve(part: i8) {
    let data = import_chars("inputs/3-test");

    use std::time::Instant;
    let now = Instant::now();

    let answer = match part {
        1 => solve_part_one(data),
        2 => solve_part_two(data),
        _ => panic_any("ahhh"),
    };

    println!("Answer: {:?}", answer);

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}

fn solve_part_one(data: Vec<char>) -> isize {
    let mut traveled = 0;

    let mut waypoint_pattern: VecDeque<char> = VecDeque::from(['r', 'o', 'y', 'g', 'b', 'v']);

    data.iter().for_each(|nextWaypoint| {
        let pop = waypoint_pattern.pop_front().unwrap();
        waypoint_pattern.push_back(pop);

        traveled += 1;

        while waypoint_pattern.get(0).unwrap() != nextWaypoint {
            let pop = waypoint_pattern.pop_front().unwrap();
            waypoint_pattern.push_back(pop);

            traveled += 1;
        }
    });

    traveled
}

//////////////////////////////////////////////////////////////////////////

fn solve_part_two(data: Vec<char>) -> isize {
    let mut traveled = 0;

    println!("guess {:?}", data.len() * 6);
    let mut waypoint_pattern: VecDeque<char> = VecDeque::from(['r', 'o', 'y', 'g', 'b', 'v']);

    let x = ['r', 'v', 'b', 'g', 'y', 'o'];

    let mut instructionMap: HashMap<char, Vec<char>> = HashMap::new();

    data.iter().for_each(|wp| {
        let found = instructionMap.get_mut(wp);
        if found.is_none() {
            instructionMap.insert(*wp, vec![*wp]);
        } else {
            found.unwrap().push(*wp);
        }
    });

    x.iter().for_each(|x| {
        let instructions = instructionMap.get(x);

        if !instructions.is_none() {
            instructions.unwrap().iter().for_each(|wp| {
                let pop = waypoint_pattern.pop_front().unwrap();
                waypoint_pattern.push_back(pop);

                traveled += 1;

                while waypoint_pattern.get(0).unwrap() != wp {
                    let pop = waypoint_pattern.pop_front().unwrap();
                    waypoint_pattern.push_back(pop);

                    traveled += 1;
                }
            })
        }
    });

    traveled
}

fn import(path: &str) -> Vec<char> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    let mut chars: Vec<char> = vec![];

    reader
        .lines()
        .for_each(|l| l.unwrap().chars().for_each(|c| chars.push(c)));

    chars
}
