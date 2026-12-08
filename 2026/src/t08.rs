use crate::prelude::*;

#[allow(unused)]
pub fn solve_08(part: usize, input: String) -> i64 {
    let lines = Lines::parse(input);
    let mut w = lines[0].split(": ").skip(1).next().unwrap().to_owned();
    let seedlen = w.len();
    let mut start: usize = lines[1]
        .split(": ")
        .skip(1)
        .next()
        .unwrap()
        .parse()
        .unwrap();
    start = start + if part == 2 { 100000000000000 } else { 0 };
    let length: usize = lines[2]
        .split(": ")
        .skip(1)
        .next()
        .unwrap()
        .parse()
        .unwrap();
    println!("seed: {w}, start: {start}, length: {length}");
    let mut flip = false;
    loop {
        // find which iteration will have produced the target
        let (final_i, its_target, its_end) = (1usize..)
            .filter_map(|i| {
                let begin = seedlen + i * (i - 1) / 2;
                let end = begin + i;
                if begin <= start && start < end {
                    Some((i, begin, end))
                } else {
                    None
                }
            })
            .next()
            .unwrap();
        let end = start + length - 1;
        let offset = start - its_target;
        println!("{final_i} {its_target} {its_end}");
        if end < its_end {
            // we fit fully
            start = 2 * final_i - offset - length + 1;
            flip = !flip;
        } else {
            break;
        }
    }

    for i in 1..start + length {
        assert!(w.len() == seedlen + i * (i - 1) / 2);
        w += &w[i - 1..(i - 1) * 2 + 1].chars().rev().collect::<String>();
        if w.len() >= start + length {
            let result = &w[start - 1..start - 1 + length];
            println!(
                "{}, {}, flipped={flip}",
                result,
                result.chars().rev().collect::<String>()
            );
            break;
        }
    }
    0
}
