#![allow(dead_code)]

use crate::utils::import::import_lines_isize;
use std::collections::HashMap;
use std::panic::panic_any;

pub fn solve(part: i8) {
    let data = import_lines_isize("inputs/1");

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

fn solve_part_one(data: Vec<isize>) -> isize {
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
    sortable.reverse();
    let answer =
        sortable.get(0).unwrap().1 * sortable.get(1).unwrap().1 * sortable.get(2).unwrap().1;
    answer
}

//////////////////////////////////////////////////////////////////////////

pub fn solve_part_two(data: Vec<isize>) -> isize {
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
    let answer =
        sortable.get(0).unwrap().1 * sortable.get(1).unwrap().1 * sortable.get(2).unwrap().1;
    answer
}
