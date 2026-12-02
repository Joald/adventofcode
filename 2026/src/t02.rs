use crate::prelude::*;

#[allow(unused)]
pub fn solve_02(part: usize, input: String) -> i64 {
    let lines = Lines::parse(input);
    let line = lines[0].clone();
    let nums = line.chars().map(|c| {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("garbage input: {c}")
        }
    }).collect_vec();
    if part == 1 {
        let mut pos = 0;
        for num in nums {
            dprintln!("num={num}, pos={pos}");
            let pm = pos % 6;
            if num > pm {
                pos += num - pm;
            } else {
                pos += (6 - pm) + num;
            }
        }
        pos
    } else {
        let mut cnts = BTreeMap::new();
        for num in nums {
            *cnts.entry(num).or_insert(0) += 1;
        }

        let possibles = (0..6).filter(|k| cnts.contains_key(k)).collect_vec();
        possibles.iter().permutations(possibles.len()).map(|perm| {
            let result = std::iter::once(&0).chain(perm.clone()).tuple_windows().map(|(prev, next)| {
                if next > prev {
                    next - prev
                } else {
                    (6 - prev) + next
                }
            }).sum::<i64>();
            dprintln!("perm: {perm:?}, result: {result}");
            result
        }).max().unwrap() + cnts.into_iter().map(|(_, cnt)| (cnt - 1) * 6).sum::<i64>()

    }


}
