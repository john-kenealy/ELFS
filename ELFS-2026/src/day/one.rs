#![allow(dead_code)]

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    let data = import("inputs/1");

    use std::time::Instant;
    let now = Instant::now();

    let answer = solver(data);

    println!("Answer: {:?}", answer);

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}

fn solver(data: Vec<isize>) -> isize {
    let mut counted = HashMap::new();

    data.iter().for_each(|id| {
        let found = counted.get(id);
        if found.is_none() {
            counted.insert(id, 1);
        } else {
            counted.insert(id, found.unwrap() + 1);
        }
    });

    let mut sortable: Vec<_> = counted.iter().map(|(&id, count)| (count, id)).collect();

    sortable.sort();
    let answer = sortable.get(0).unwrap().1 * sortable.get(1).unwrap().1 * sortable.get(2).unwrap().1;
    answer
}

fn import(path: &str) -> Vec<isize> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    reader
        .lines()
        .map(|l| l.expect("where number"))
        .map(|l| l.parse::<isize>().unwrap())
        .collect()
}

//////////////////////////////////////////////////////////////////////////

pub fn solve_two() {
    let data = import("inputs/1");

    use std::time::Instant;
    let now = Instant::now();

    let answer = solver(data);

    println!("Answer: {:?}", answer);

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}

