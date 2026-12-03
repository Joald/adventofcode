use crate::prelude::*;

#[allow(unused)]
pub fn solve_03(part: usize, input: String) -> i64 {
    let (coords, Coord { x: minx, y: miny }, Coord { x: maxx, y: maxy }) =
        BinaryCoords::parse(input);
    let squares = |(x, y): (i64, i64)| {
        (1..maxx.max(maxy) + 1)
            .map(move |size| {
                let offsets = if part == 1 { (0..1) } else { (0..size) };
                offsets.map(move |offset| {
                    let (nx, ny) = (x + size, y + size);
                    [
                        (x, y),
                        (x - offset, ny - offset),
                        (nx - 2 * offset, ny),
                        (nx - offset, y + offset),
                    ]
                })
            })
            .flatten()
    };
    coords
        .clone()
        .into_iter()
        .map(|(x, y)| {
            squares((x, y))
                .inspect(|pts| dprintln!("b {:?}", pts.to_owned()))
                .filter(|pts| pts.into_iter().all(|(x, y)| coords.contains(&(*x, *y))))
                .inspect(|pts| dprintln!("a {:?}", pts.to_owned()))
                .count() as i64
        })
        .sum()
}

/*
............
..#.#....... (0, 0) (2, 0)
............
..#.#....... (0, 2) (2, 2)
............
............
..#......... (0, 0)
.#.#........ (-1 = x - offset, 1 = ny - offset) (1 = 0 + 2 - 1 = nx - offset, 1 = 0 + 1 = y + offset)
..#......... (0 = nx - 2 * offset, 2 = ny)
............
............


*/
