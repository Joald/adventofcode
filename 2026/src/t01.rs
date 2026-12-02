use crate::prelude::*;

#[allow(unused)]
pub fn solve_01(part: usize, input: String) -> i64 {
    let nums = Numbers::parse(input);
    let mut cntr = HashMap::new();
    for num in nums {
        *cntr.entry(num).or_insert(0) += 1;
    }
    if part == 1 {
        let k1 = *cntr.iter().max_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k1);
        let k2 = *cntr.iter().max_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k2);
        let k3 = *cntr.iter().max_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k3);

        k1 * k2 * k3
    } else {
        let k1 = *cntr.iter().min_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k1);
        let k2 = *cntr.iter().min_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k2);
        let k3 = *cntr.iter().min_by_key(|(_, v)| *v).unwrap().0;
        cntr.remove(&k3);

        k1 * k2 * k3
    }
}
