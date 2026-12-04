use crate::prelude::*;

#[allow(unused)]
pub fn solve_04(part: usize, input: String) -> i64 {
    if part == 1 {
        Lines::parse(input)
    } else {
        vec![input.chars().filter(|c| *c != '\n').collect()]
    }
    .into_iter()
    .map(|line| {
        for stencil_size in (1..line.len() as i64 + 1) {
            let mut chars = HashMap::new();
            for (i, c) in line.chars().enumerate() {
                if c != '?' {
                    chars
                        .entry(i as i64 % stencil_size)
                        .or_insert(HashSet::new())
                        .insert(c);
                }
            }
            if chars.iter().all(|(pos_mod, set)| set.len() == 1) {
                return stencil_size;
            }
        }
        line.len() as i64
    })
    .sum()
}
