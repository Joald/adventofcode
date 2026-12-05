use crate::prelude::*;

#[allow(unused)]
pub fn solve_05(part: usize, input: String) -> i64 {
    #[derive(Clone, Copy)]
    enum Btn {
        Num(i64),
        Mult(i64),
        Div(i64),
        Subst(i64, i64),
        Oct,
        Bksp,
    }
    use Btn::*;
    let press = |prev, btn| match btn {
        Num(num) => prev * 10 + num,
        Mult(mult) => prev * mult,
        Div(div) => prev / div,
        Subst(from, to) => {
            let mut result = 0;
            let mut cur = prev;
            let mut mult = 1;
            while (cur != 0) {
                if cur % 10 == from {
                    result += to * mult;
                } else {
                    result += (cur % 10) * mult;
                }
                cur /= 10;
                mult *= 10;
            }
            if from == 0 && prev == 0 { to } else { result }
        }
        Oct => format!("{prev:o}").parse().unwrap(),
        Bksp => prev / 10,
    };
    assert!(press(1234567890, Subst(1, 2)) == 2234567890);

    let btns = input
        .trim()
        .split(" ")
        .map(|w| {
            let w = &w[1..w.len() - 1];
            match w {
                "bksp" => Bksp,
                "oct" => Oct,
                _ if w.starts_with('*') => Mult(w[1..].parse().unwrap()),
                _ if w.starts_with('/') => Div(w[1..].parse().unwrap()),
                _ if w.contains("->") => {
                    let (from, to) = w.split_once("->").unwrap();
                    Subst(from.parse().unwrap(), to.parse().unwrap())
                }
                _ => Num(w.parse().unwrap()),
            }
        })
        .collect_vec();

    let mut results = hash![0i64];
    for _ in if part == 1 { 0..3 } else { 0..1000 } {
        let mut partials = vec![];
        for prev in results.iter() {
            for btn in btns.iter() {
                let result = press(*prev, *btn);
                if part == 1 || result < 10000 {
                    partials.push(result);
                }
            }
        }
        let prevlen = results.len();
        results.extend(partials.into_iter());
        if results.len() == prevlen {
            break;
        }
    }
    results.into_iter().sum()
}
