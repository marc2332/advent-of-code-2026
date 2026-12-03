fn main() {
    let input = include_str!("./input.txt");

    p1(input);
    p2(input);
}

fn p1(input: &str) {
    const PATTERN: &str = "roygbv";

    let mut acc_pos = 0;

    let mut prev_pos = 0;
    for char in input.trim().chars() {
        let new_pos = PATTERN.find(char).unwrap();
        let mut offset = 0 ;
        if new_pos <= prev_pos {
            offset += new_pos + (PATTERN.len() - prev_pos);
        } else {
            offset += new_pos -prev_pos;
        }

        acc_pos += offset;
        prev_pos = new_pos;
    }

    println!("{acc_pos:?}");
}

fn p2(input: &str) {
    const PATTERN: &str = "roygbv";

    let mut counts = [0; 6];

    for char in input.trim().chars() {
        let pos = PATTERN.find(char).unwrap();
        counts[pos] += 1;
    }

    let mut prev_pos = 0;
    let mut acc_pos = 0;

    for _ in 0..counts.iter().sum() {
        for distance in (1..=PATTERN.len()).rev() {
            let new_pos = (prev_pos + distance) % PATTERN.len();

            if counts[new_pos] > 0 {
                counts[new_pos] -= 1;
                acc_pos += distance;
                prev_pos = new_pos;

                break;
            }
        }
    }

    println!("{acc_pos}");

}
