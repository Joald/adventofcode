#[allow(unused)]
use crate::prelude::*;

#[allow(unused)]
pub fn solve_09(part: usize, input: String) -> i64 {
    let mut coords = Coords::parse(input);
    let (topleft, botright) = Coords::bounds(&coords);
    println!("topleft: {topleft:?}, botright: {botright:?}");
    println!("{}", Coords::show(&coords));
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
    println!("{}", Coords::show(&coords));

    macro_rules! cant_go_up {
        ($i: expr, $j:expr) => {
            "JL-#".contains(coords[&($i - 1)][$j])
        };
    }
    macro_rules! cant_go_down {
        ($i: expr, $j:expr) => {
            "F7-#".contains(coords[&($i + 1)][$j])
        };
    }
    macro_rules! cant_go_left {
        ($i: expr, $j:expr) => {
            "7J|#".contains(coords[$i][&($j - 1)])
        };
    }
    macro_rules! cant_go_right {
        ($i: expr, $j:expr) => {
            "LF|#".contains(coords[$i][&($j + 1)])
        };
    }

    for i in (topleft.x..botright.x + 1) {
        for j in (topleft.y..botright.y + 1) {
            let c = coords[i][j];
            if c != '.' {
                continue;
            }
            // detect corners
            if cant_go_up!(i, j) && cant_go_left!(i, j) {
                coords.get_mut(&i).insert(j, 'F');
            }
        }
    }
    println!("{}", Coords::show(&coords));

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
