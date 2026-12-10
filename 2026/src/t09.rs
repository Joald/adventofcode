#[allow(unused)]
use crate::prelude::*;

#[allow(unused)]
pub fn solve_09(part: usize, input: String) -> i64 {
    let mut coords = Coords::parse(input);
    let (topleft, botright) = Coords::bounds(&coords);
    println!("topleft: {topleft:?}, botright: {botright:?}");

    macro_rules! disp {
        () => {
            println!("{}", Coords::show(&coords));
        };
        ($xy:expr) => {
            println!(
                "{}",
                Coords::show_with_opts(
                    &coords,
                    CoordsDisplayOpts {
                        highlight: vec![Coord::from_pair($xy)]
                    }
                )
            )
        };
    }
    disp!();

    // add padding
    for i in (topleft.x - 1..botright.x + 2) {
        coords
            .entry(i)
            .or_insert(BTreeMap::new())
            .insert((topleft.y - 1), '#');
        coords
            .entry(i)
            .or_insert(BTreeMap::new())
            .insert((botright.y + 1), '#');
    }
    for i in (topleft.y - 1..botright.y + 2) {
        coords
            .entry(topleft.x - 1)
            .or_insert(BTreeMap::new())
            .insert(i, '#');
        coords
            .entry(botright.x + 1)
            .or_insert(BTreeMap::new())
            .insert(i, '#');
    }
    disp!();

    macro_rules! cant_go_up {
        ($i: expr, $j:expr) => {
            "JL-#".contains(coords[&($i - 1)][&$j])
        };
    }
    macro_rules! has_to_go_up {
        ($i: expr, $j:expr) => {
            "F7|".contains(coords[&($i - 1)][&$j])
        };
    }
    macro_rules! cant_go_down {
        ($i: expr, $j:expr) => {
            "F7-#".contains(coords[&($i + 1)][&$j])
        };
    }
    macro_rules! has_to_go_down {
        ($i: expr, $j:expr) => {
            "JL|".contains(coords[&($i + 1)][&$j])
        };
    }
    macro_rules! cant_go_left {
        ($i: expr, $j:expr) => {
            "7J|#".contains(coords[&$i][&($j - 1)])
        };
    }
    macro_rules! has_to_go_left {
        ($i: expr, $j:expr) => {
            "LF-".contains(coords[&$i][&($j - 1)])
        };
    }
    macro_rules! cant_go_right {
        ($i: expr, $j:expr) => {
            "LF|#".contains(coords[&$i][&($j + 1)])
        };
    }
    macro_rules! has_to_go_right {
        ($i: expr, $j:expr) => {
            "J7-".contains(coords[&$i][&($j + 1)])
        };
    }
    macro_rules! possibles {
        ($i:expr, $j:expr) => {{
            let mut possibles = "FL7J-|".chars().collect::<HashSet<_>>();
            if cant_go_up!($i, $j) {
                for c in "LJ|".chars() {
                    possibles.remove(&c);
                }
            }
            if cant_go_down!($i, $j) {
                for c in "F7|".chars() {
                    possibles.remove(&c);
                }
            }
            if cant_go_left!($i, $j) {
                for c in "7J-".chars() {
                    possibles.remove(&c);
                }
            }
            if cant_go_right!($i, $j) {
                for c in "LF-".chars() {
                    possibles.remove(&c);
                }
            }
            if has_to_go_up!($i, $j) {
                for c in "7F-".chars() {
                    possibles.remove(&c);
                }
            }
            if has_to_go_down!($i, $j) {
                for c in "LJ-".chars() {
                    possibles.remove(&c);
                }
            }
            if has_to_go_left!($i, $j) {
                for c in "FL|".chars() {
                    possibles.remove(&c);
                }
            }
            if has_to_go_right!($i, $j) {
                for c in "7J|".chars() {
                    possibles.remove(&c);
                }
            }
            possibles
        }};
    }

    macro_rules! cset {
        ($i:expr, $j:expr, $c:expr) => {
            coords.get_mut(&$i).unwrap().insert($j, $c)
        };
    };
    let mut discarded = HashMap::new();
    macro_rules! undiscarded {
        ($i:expr, $j:expr) => {
            possibles!($i, $j)
                .difference(&discarded.get(&($i, $j)).unwrap_or(&hash![]))
                .copied()
        };
    }

    macro_rules! hammer {
        () => {
            loop {
                let mut did_something = false;
                for i in (topleft.x..botright.x + 1) {
                    for j in (topleft.y..botright.y + 1) {
                        let c = coords[&i][&j];
                        if c != '.' {
                            continue;
                        }
                        let ccs = undiscarded!(i, j).collect_vec();
                        if ccs.len() == 1 {
                            let cc = ccs.into_iter().next().unwrap();
                            cset!(i, j, cc);
                            did_something = true;
                        }
                    }
                }
                if !did_something {
                    break;
                }
            }
        };
    }
    hammer!();

    if part == 2 {
        macro_rules! next_unfilled {
            () => {
                coords
                    .iter()
                    .filter_map(|(i, row)| {
                        row.iter()
                            .filter(|(_, c)| **c == '.')
                            .map(|(j, _)| (*i, *j))
                            .next()
                    })
                    .next()
            };
        };
        macro_rules! no_impossibles {
            () => {
                (topleft.x..botright.x + 1)
                    .cartesian_product(topleft.y..botright.y + 1)
                    .all(|(i, j)| coords[&i][&j] != '.' || undiscarded!(i, j).next().is_some())
            };
        };

        macro_rules! neis {
            ($i:expr,$j:expr) => {
                match coords[&$i][&$j] {
                    '|' => Some((($i - 1, $j), ($i + 1, $j))),
                    '-' => Some((($i, $j - 1), ($i, $j + 1))),
                    'F' => Some((($i + 1, $j), ($i, $j + 1))),
                    '7' => Some((($i + 1, $j), ($i, $j - 1))),
                    'J' => Some((($i - 1, $j), ($i, $j - 1))),
                    'L' => Some((($i - 1, $j), ($i, $j + 1))),
                    '.' => None,
                    _ => panic!("wut? i={}, j={}, c={}", $i, $j, coords[&$i][&$j]),
                }
            };
        };

        macro_rules! all_done {
            () => {{
                if coords.values().any(|row| row.values().any(|c| *c == '.')) {
                    false
                } else {
                    let mut visited = HashSet::new();
                    let mut result = true;
                    let (i, j) = (topleft.x..botright.x + 1)
                        .cartesian_product(topleft.y..botright.y + 1)
                        .filter(|(i, j)| coords[&i][&j] != '#')
                        .next()
                        .unwrap();
                    let Some((mut cur, orig_right)) = neis!(i, j) else {
                        continue;
                    };
                    print!("Checking from {i},{j}, cur={cur:?}, right={orig_right:?}");
                    visited.insert((i, j));

                    while !visited.contains(&cur) && coords[&cur.0][&cur.1] != '.' {
                        print!("{},{} => ", cur.0, cur.1);
                        visited.insert(cur);
                        let (left, right) = neis!(cur.0, cur.1).unwrap();
                        cur = if visited.contains(&left) { right } else { left };
                    }
                    visited.len()
                        == (topleft.x..botright.x + 1)
                            .cartesian_product(topleft.y..botright.y + 1)
                            .filter(|(i, j)| coords[&i][&j] != '#')
                            .count()
                }
            }};
        };

        macro_rules! no_bad_cycles {
            () => {{
                let mut visited = HashSet::new();
                let mut result = true;
                'outer: for i in topleft.x..botright.x + 1 {
                    for j in topleft.y..botright.y + 1 {
                        if ".#".contains(coords[&i][&j]) {
                            continue;
                        }
                        if visited.contains(&(i, j)) {
                            continue;
                        }
                        let Some((mut cur, orig_right)) = neis!(i, j) else {
                            continue;
                        };
                        print!("Checking from {i},{j}, cur={cur:?}, right={orig_right:?}");
                        visited.insert((i, j));

                        while !visited.contains(&cur) && coords[&cur.0][&cur.1] != '.' {
                            print!("{},{} => ", cur.0, cur.1);
                            visited.insert(cur);
                            let (left, right) = neis!(cur.0, cur.1).unwrap();
                            if left == orig_right || right == orig_right {
                                println!("bah! saw {orig_right:?}");
                                result = false;
                                break 'outer;
                            }
                            cur = if visited.contains(&left) { right } else { left };
                        }
                        println!("ok!")
                    }
                }
                if result {
                    println!("okk!");
                }
                result
            }};
        };

        'outer: while let Some((i, j)) = next_unfilled!() {
            for c in undiscarded!(i, j).collect_vec() {
                println!("Trying to put {c} @ ({i},{j})");
                let coords_backup = coords.clone();
                cset!(i, j, c);
                disp!();

                hammer!();
                disp!();
                if all_done!() {
                    println!("All done!");
                    break 'outer;
                }
                macro_rules! fuck_it {
                    () => {
                        println!(
                            "Restoring backup after a fackup - {c} is not the way for {i},{j}"
                        );
                        coords = coords_backup;
                        disp!();
                        discarded.entry((i, j)).or_insert(hash![]).insert(c);
                        continue;
                    };
                }
                if !no_impossibles!() {
                    println!("impossibles found!");
                    fuck_it!();
                }
                if !no_bad_cycles!() {
                    println!("cycles found!");
                    fuck_it!();
                }

                let mut s = vec![];
                let mut avoid = None;
                macro_rules! backtrack {
                    () => {
                        avoid = s.pop();
                        println!("Backtracking over {avoid:?}");
                        coords = coords_backup.clone();
                        for (i, j, c) in s.iter() {
                            cset!(*i, *j, *c);
                        }
                        hammer!();

                        disp!();
                    };
                }

                let result = loop {
                    let (i, j) = next_unfilled!().unwrap();
                    print!("Filling up {i},{j} (current stack: {s:?})");
                    disp!((i, j));
                    let next_c = if let Some((ai, aj, ac)) = avoid {
                        avoid = None;
                        let c = undiscarded!(i, j)
                            .sorted()
                            .skip_while(|c| *c != ac)
                            .skip(1)
                            .next();
                        print!(" but have to avoid ({ai},{aj},{ac}) so going with {c:?}");
                        println!(" out of {:?}", undiscarded!(i, j).sorted().collect_vec());
                        if let Some(c) = c {
                            c
                        } else if s.is_empty() {
                            println!("Ran out of stack to backtrack to!");
                            break false;
                        } else {
                            backtrack!();
                            continue;
                        }
                    } else {
                        let c = undiscarded!(i, j).sorted().next().unwrap();
                        print!(" so we got {c}");
                        println!(" out of {:?}", undiscarded!(i, j).sorted().collect_vec());
                        c
                    };
                    cset!(i, j, next_c);
                    disp!((i, j));
                    s.push((i, j, next_c));
                    hammer!();
                    disp!();
                    if all_done!() {
                        println!("All filled!");
                        break true;
                    }
                    if no_impossibles!() && no_bad_cycles!() {
                        continue;
                    } else if s.is_empty() {
                        println!("Ran out of stack to backtrack to!");
                        break false;
                    } else {
                        backtrack!();
                    }
                };
                if result {
                    break 'outer;
                } else {
                    fuck_it!();
                }
            }
        }
    }

    coords
        .into_iter()
        .map(|(i, row)| {
            row.into_iter()
                .map(|(j, c)| {
                    let base = match c {
                        '|' => 2,
                        '-' => 3,
                        'F' => 5,
                        '7' => 7,
                        'L' => 11,
                        'J' => 13,
                        _ => 0,
                    };
                    (1 + i + 1000 * j) * base
                })
                .sum::<i64>()
        })
        .sum()
}
