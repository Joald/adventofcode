use crate::prelude::*;

#[allow(unused)]
pub fn solve_06(part: usize, input: String) -> i64 {
    let lines = Lines::parse(input);
    let mut neis = HashMap::new();
    for line in lines {
        let (lhs, rhs) = line.split_once("-").unwrap();
        let lhs = lhs.parse::<i64>().unwrap();
        for x in rhs.split(",") {
            let other = x.parse().unwrap();
            neis.entry(lhs).or_insert(vec![]).push(other);
            neis.entry(other).or_insert(vec![]).push(lhs);
        }
    }
    let side: usize = neis.len().sqrt();
    assert!(side * side == neis.len());
    let corners = neis
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .collect_vec();
    assert!(corners.len() == 4);
    let mut grid = vec![vec![-1; side]; side];
    let mut rgrid = HashMap::<i64, (i64, i64)>::new();
    let start = corners[0];
    println!("start={start}");
    macro_rules! grid_set {
        ($x:expr, $y:expr, $val:expr) => {
            grid[$x as usize][$y as usize] = $val;
            rgrid.entry($val).insert_entry(($x, $y));
        };
    };
    grid_set!(0, 0, start);
    {
        let mut col = neis[&start][0];
        let mut i = 1;
        while neis[&col].len() == 3 {
            grid_set!(0, i, col);
            i += 1;
            let nexts = neis[&col]
                .iter()
                .filter(|nei| neis[*nei].len() == 3 && !rgrid.contains_key(nei))
                .collect_vec();
            if nexts.len() == 0 {
                grid_set!(
                    0,
                    i,
                    *neis[&col]
                        .iter()
                        .find(|nei| neis[*nei].len() == 2 && !rgrid.contains_key(nei))
                        .unwrap()
                );
                break;
            }
            assert!(nexts.len() == 1);
            col = *nexts[0];
        }
    }

    let mut row = neis[&start][1];
    let mut i = 1;
    while neis[&row].len() == 3 {
        grid_set!(i, 0, row);
        i += 1;
        let nexts = neis[&row]
            .iter()
            .filter(|nei| neis[*nei].len() == 3 && !rgrid.contains_key(nei))
            .collect_vec();
        if nexts.len() == 0 {
            grid_set!(
                i,
                0,
                *neis[&row]
                    .iter()
                    .find(|nei| neis[*nei].len() == 2 && !rgrid.contains_key(nei))
                    .unwrap()
            );
            break;
        }
        assert!(nexts.len() == 1);
        row = *nexts[0];
    }

    assert!(rgrid.len() == side * 2 - 1);

    for i in 1..side as i64 {
        // invariant: grid[i-1] is filled
        for j in 1..side as i64 {
            let nexts = neis[&grid[i as usize - 1][j as usize]]
                .iter()
                .filter(|nei| {
                    neis[&grid[i as usize][j as usize - 1]].contains(nei)
                        && !rgrid.contains_key(nei)
                })
                .collect_vec();
            assert!(nexts.len() == 1);
            grid_set!(i, j, *nexts[0]);
        }
    }

    assert!(rgrid.len() == neis.len());

    if part == 1 {
        grid[side / 2][side / 2]
    } else {
        let (x1, y1) = rgrid[&1];
        let (x2, y2) = rgrid[&2];
        let (x3, y3) = rgrid[&3];
        let (tx1, ty1) = if is_example() { (11, 20) } else { (47, 30) };
        let (tx2, ty2) = if is_example() { (10, 22) } else { (29, 59) };
        let (tx3, ty3) = if is_example() { (12, 20) } else { (56, 35) };
        let res = if is_example() { 7 } else { 2026 };
        let (rx, ry) = rgrid[&res];
        let deltas =
            |(x1, y1), (x2, y2), (x3, y3)| (x1 - x2, x1 - x3, x2 - x3, y1 - y2, y1 - y3, y2 - y3);
        let target = deltas((tx1, ty1), (tx2, ty2), (tx3, ty3));
        let transforms = [
            |(x, y): (i64, i64)| (x, y),
            |(x, y): (i64, i64)| (-x, y),
            |(x, y): (i64, i64)| (x, -y),
            |(x, y): (i64, i64)| (-x, -y),
            |(x, y): (i64, i64)| (y, x),
            |(x, y): (i64, i64)| (-y, x),
            |(x, y): (i64, i64)| (y, -x),
            |(x, y): (i64, i64)| (-y, -x),
        ];
        for t in transforms {
            if target == deltas(t(rgrid[&1]), t(rgrid[&2]), t(rgrid[&3])) {
                let (x, y) = t(rgrid[&res]);
                let (x1, y1) = t(rgrid[&1]);
                panic!("{},{}", x - x1 + tx1, y - y1 + ty1);
            }
        }
        -1
    }
}
