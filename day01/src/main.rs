use std::collections::HashMap;

fn main() {
    let input = include_str!("./input.txt");

    p1(input);
    p2(input);
}

fn p1(input: &str) {
    let numbers = input.lines().map(|l| l.to_string().parse().unwrap()).collect::<Vec<u64>>();



    let mut counts = HashMap::<u64, i32>::default();

    for n in numbers {
        *counts.entry(n).or_default() += 1;
    }

    let mut results = counts.into_iter().collect::<Vec<(u64, i32)>>();

    results.sort_by(|a, b| b.1.cmp(&a.1));

    let rank = results[0..3].iter().map(|x| x.0).collect::<Vec<_>>();

    let num: u64 = rank.iter().product();

    println!("{num:?}");
}

fn p2(input: &str) {
    let numbers = input.lines().map(|l| l.to_string().parse().unwrap()).collect::<Vec<u64>>();



    let mut counts = HashMap::<u64, i32>::default();

    for n in numbers {
        *counts.entry(n).or_default() += 1;
    }

    let mut results = counts.into_iter().collect::<Vec<(u64, i32)>>();

    results.sort_by(|a, b| a.1.cmp(&b.1));

    let rank = results[0..3].iter().map(|x| x.0).collect::<Vec<_>>();

    let num: u64 = rank.iter().product();

    println!("{num:?}");
}
