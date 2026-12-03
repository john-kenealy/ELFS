#![allow(dead_code)]

use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn import_chars(path: &str) -> Vec<char> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    let mut chars: Vec<char> = vec![];

    reader
        .lines()
        .for_each(|l| l.unwrap().chars().for_each(|c| chars.push(c)));

    chars
}

pub fn import_lines_isize(path: &str) -> Vec<isize> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    reader
        .lines()
        .map(|l| l.expect("where number"))
        .map(|l| l.parse::<isize>().unwrap())
        .collect()
}

pub fn import_lines_string(path: &str) -> Vec<String> {
    let doc = File::open(path).expect("where file");
    let reader = BufReader::new(doc);

    reader
        .lines()
        .map(|l| l.expect("where number"))
        .collect()
}