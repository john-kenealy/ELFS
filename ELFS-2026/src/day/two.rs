#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    let data = import("inputs/2");

    use std::time::Instant;
    let now = Instant::now();

    let answer = solver(data);

    println!("Answer: {:?}", answer);

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}

fn solver(data: Vec<char>) -> isize {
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

fn import(path: &str) -> Vec<char> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    let mut chars: Vec<char> = vec![];

    reader
        .lines()
        .for_each(|l| l.unwrap().chars().for_each(|c| chars.push(c)));

    chars
}

//////////////////////////////////////////////////////////////////////////

pub fn solve_two() {
    let data = import("inputs/2");

    use std::time::Instant;
    let now = Instant::now();

    let answer = solver_two(data);

    println!("Answer: {:?}", answer);

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}

fn solver_two(data: Vec<char>) -> isize {
    let mut traveled = 0;

    println!("guess {:?}", data.len()*6);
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

    // println!("instruction map {:?}", instructionMap);
    x.iter().for_each(|x| {

        let instructions = instructionMap.get(x);

        if !instructions.is_none() {
            instructions.unwrap().iter().for_each(|wp| {

                // println!("waypoint pattern x {:?}", waypoint_pattern);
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
