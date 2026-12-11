#[allow(unused)]
use crate::prelude::*;

#[allow(unused)]
pub fn solve_10(part: usize, input: String) -> i64 {
    input
        .split("\n\n")
        .map(|region| {
            let coords = Coords::parse_str(region);
            let (topleft, botright) = Coords::bounds(&coords);

            macro_rules! bounds {
                () => {
                    (topleft.x..botright.x + 1).cartesian_product(topleft.y..botright.y + 1)
                };
            }

            let robots = bounds!().filter(|(x, y)| coords[x][y] == '@').collect_vec();
            let shelters = bounds!().filter(|(x, y)| coords[x][y] == 'S').collect_vec();
            let mut visited = HashMap::new();
            macro_rules! neis {
                ($x:expr,$y:expr) => {
                    neis($x, $y, &coords, NeiDirs::BaseFour)
                        .into_iter()
                        .filter(|(x, y, c)| !visited.contains_key(&(*x, *y)) && *c != '#')
                };
            }
        
            // for part 1, any direction is equivalent, so go from the target
            // to build visited into a "where to go next" hint
            let p1sum = shelters
                .into_iter()
                .map(|(rx, ry)| {
                    let mut q = vec![(rx, ry, 0)];
                    visited.insert((rx, ry), (-1, -1));
                    let mut result = -1;
                    while let Some((x, y, cnt)) = q.pop() {
                        for (nx, ny, c) in neis!(x, y).collect_vec() {
                            if c == '@' {
                                result = cnt + 1;
                            }
                            visited.insert((nx, ny), (x, y));
                            q.push((nx, ny, cnt + 1));
                        }
                    }
                    result
                })
                .sum::<i64>();
            if part == 1 {
                p1sum
            } else {
                let hint: HashMap<_,_> = visited.into_iter().map(|(from, to)| (Coord::from_pair(from), Coord::from_pair(to))).collect();
                enum Dir {
                    Up,
                    Down,
                    Left,
                    Right,
                }
                use Dir::*;
                struct Candidate {
                    dir: Dir,
                    positions: Vec<Coord>,
                }
                struct Decision {
                    from: Vec<Coord>,
                    taken: Candidate,
                    remaining: Vec<Candidate>,
                }
                let shift = |coord, dir| match dir {
                    Up => coord - pt(-1, 0),
                    Down => coord - pt(1, 0),
                    Left => coord - pt(0, -1),
                    Right => coord - pt(0, 1),
                };
                let s = vec![];
                let start = robots.into_iter().map(Coord::from_pair).collect_vec();
                let finish = shelters.into_iter().map(Coord::from_pair).collect_vec();
                let mut cur = start.clone();
                let mut min_result = i64::MAX;

                macro_rules! at {
                    ($coord:expr) => {
                        coords[&$coord.x][&$coord.y]
                    };
                }
                macro_rules! all_done {
                    () => {
                        cur.iter().all(|c| at!(c) == 'S')
                    };
                }
                loop {
                    if cur == finish {
                        min_result = min_result.min(s.len() as i64);
                    }

                    let mut cands = [Up, Down, Left, Right]
                        .into_iter()
                        .map(|dir| {
                            Candidate {
                                dir,
                                positions: cur
                                    .iter()
                                    .map(|c| shift(*c, dir))
                                    // shift back any that go into walls
                                    .zip(cur.iter())
                                    .map(|(t, c)| if at!(t) == '#' { *c } else { t })
                                    .collect_vec(),
                            }
                        })
                            .filter(|cand| {
                            // don't go back to the same place
                            !s.last().is_some_and(|c|c.from == cand.positions)
                            // heuristic: don't go away from the target in all positions
                            && !cand.positions.iter().zip(cur.iter()).all(|(cand_i,cur_i)| hint[cur_i] != *cand_i)
                        })
                        // worst-to-best so we can .pop() the first candidate
                        .sorted_by_key(|cand| {
                            cand.positions.iter().zip(cur.iter()).filter(|(cand_i, cur_i)|hint[cur_i] == **cand_i).count()
                        })
                        .collect_vec();
                    if cands.is_empty() {
                        //backtrack 
                        let Some(Decision {
                            from,_,remaining
                        }) = s.pop() else {
                            break;
                        };


                    } else {
                        let cand = cands.pop().unwrap();
                        s.push(Decision {
                            from:cur,
                            taken:cand.clone(),
                            remaining:cands
                        });
                        cur = 

                    }

                }

                min_result
            }
        })
        .product()
}
