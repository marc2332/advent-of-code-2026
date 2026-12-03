use std::collections::HashSet;

fn main() {
    let input = include_str!("./input.txt");

    p1(input);
    p2(input);
}

fn p1(input: &str) {
    let chars = input.lines().map(|l| l.chars().collect::<Vec<char>>()).collect::<Vec<_>>();
    let mut squares = HashSet::new();

    for (li, l) in chars.iter().enumerate() {
        for (ci, c) in l.iter().enumerate() {
            if c == &'#' {
                for hv in 1..l.len() {
                    let checks = [
                        (li, ci),
                        (li, ci+hv),
                        (li+hv, ci+hv),
                        (li+hv, ci)
                    ];

                    if checks.iter().all(|(y, x)| {
                        chars.get(*y).and_then(|l| l.get(*x)) == Some(&'#')
                    }) {
                        squares.insert(checks);
                    }
                }
            }
        }
    }

    println!("{}", squares.len());
}

fn p2(input: &str) {
    let chars = input.lines().map(|l| l.chars().collect::<Vec<char>>()).collect::<Vec<_>>();
    let mut squares = HashSet::new();

    for (li, l) in chars.iter().enumerate() {
        let li = li as i32;
        for (ci, c) in l.iter().enumerate() {
            let ci = ci as i32;
            if c == &'#' {
                for hv in 1..l.len() {
                    let hv = hv as i32;
                    let checks = (0..l.len()).map(|lon|{
                        let lon = lon as i32;
                        [
                            (li, ci),
                            (li-lon, ci+hv),
                            (li+hv-lon, ci+hv+lon),
                            (li+hv, ci+lon)
                        ]
                    });

                    for check in checks {
                        if check.iter().all(|(y, x)| {
                            chars.get(*y as usize).and_then(|l| l.get(*x as usize)) == Some(&'#')
                        }) {
                            squares.insert(check);
                        }
                    }
                }
            }
        }
    }

    println!("{}", squares.len());
}
