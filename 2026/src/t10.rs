#[allow(unused)]
use crate::prelude::*;

#[allow(unused)]
pub fn solve_10(part: usize, input: String) -> i64 {
    use rayon::iter::IntoParallelIterator;
    use rayon::iter::ParallelIterator;
    input
        .split("\n\n")
        .enumerate()
        //.skip(2)
        .collect_vec()
        .into_par_iter()
        .map(|(region_i, region)| {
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
            let mut dist = HashMap::new();
            macro_rules! neis {
                ($x:expr,$y:expr) => {
                    neis($x, $y, &coords, NeiDirs::BaseFour)
                        .into_iter()
                        .filter(|(x, y, c)| !visited.contains_key(&(*x, *y)) && *c != '#')
                };
            }

            // for part 1, any direction is equivalent, so go from the target
            // to build visited into a "where to go next" hint
            let p1s = shelters
                .clone()
                .into_iter()
                .map(|(rx, ry)| {
                    let mut q = vec![(rx, ry, 0)];
                    visited.insert((rx, ry), (-1, -1));
                    dist.insert(pt(rx, ry), 0);
                    let mut result = -1;
                    while let Some((x, y, cnt)) = q.pop() {
                        for (nx, ny, c) in neis!(x, y).collect_vec() {
                            if c == '@' {
                                result = cnt + 1;
                            }
                            visited.insert((nx, ny), (x, y));
                            dist.insert(pt(nx, ny), cnt + 1);

                            q.push((nx, ny, cnt + 1));
                        }
                    }
                    result
                })
                .collect_vec();

            if part == 1 {
                p1s.into_iter().sum()
            } else {
                let lower_bound = p1s.into_iter().min().unwrap();
                let hint: HashMap<_, _> = visited
                    .into_iter()
                    .map(|(from, to)| (Coord::from_pair(from), Coord::from_pair(to)))
                    .collect();
                #[derive(Clone, Copy, Debug)]
                enum Dir {
                    Up,
                    Down,
                    Left,
                    Right,
                }
                use Dir::*;
                #[derive(Clone, Debug)]
                struct Candidate {
                    dir: Dir,
                    positions: Vec<Coord>,
                }
                #[derive(Clone, Debug)]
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
                let mut s = Vec::<Decision>::new();
                let start = robots.into_iter().map(Coord::from_pair).collect_vec();
                let finish = shelters.into_iter().map(Coord::from_pair).collect_vec();
                let mut cur = start.clone();
                let mut min_result = get_cached_line_result(region_i).unwrap_or(i64::MAX);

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
                let mut bests = HashMap::<u64, usize>::new();
                macro_rules! hash {
                    ($pos:expr) => {{
                        use std::hash::Hash;
                        use std::hash::Hasher;
                        let mut h = std::hash::DefaultHasher::new();
                        for i in $pos.iter() {
                            i.hash(&mut h);
                        }
                        h.finish()
                    }};
                }
                'outer: loop {
                    let h = hash!(cur);
                    let best = bests.entry(h).or_insert(usize::MAX);
                    if *best < s.len() {
                        println!("dup!");
                        // we were already here
                        continue;
                    }
                    *best = (*best).min(s.len());

                    dprintln!(
                        "{}",
                        Coords::show_with_opts(
                            &coords,
                            CoordsDisplayOpts {
                                highlight: cur.clone()
                            }
                        )
                    );
                    if cur == finish {
                        if (s.len() as i64) < min_result {
                            println!("{region_i}: New result: {}", s.len());
                            save_line_result_to_cache(region_i, s.len() as i64);
                        }
                        min_result = min_result.min(s.len() as i64);
                        if min_result == lower_bound {
                            return min_result;
                        }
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
                            // heuristic: don't go away from the target in all positions
                            let pessimistic = cand
                                .positions
                                .iter()
                                .zip(cur.iter())
                                .all(|(cand_i, cur_i)| hint[cur_i] != *cand_i);
                            // don't go back to a place where we visited with a smaller stack
                            let best_for_position = bests
                                .get(&hash!(cand.positions))
                                .is_none_or(|prev| *prev > s.len());
                            !pessimistic && best_for_position
                        })
                        // worst-to-best so we can .pop() the first candidate
                        .sorted_by_key(|cand| {
                            // prioritise highest number of coords moving in the right direction -
                            // meh?
                            //cand.positions.iter().zip(cur.iter()).filter(|(cand_i, cur_i)|hint[cur_i] == **cand_i).count()
                            // prioritise lowest sum of distances to target
                            std::cmp::Reverse({
                                let progress = cand
                                    .positions
                                    .iter()
                                    .zip(cur.iter())
                                    .map(|(cand_i, cur_i)| {
                                        let diff = dist[cand_i] - dist[cur_i];
                                        // penalize going back on yourself
                                        if diff < 0 { diff * 1000 } else { diff }
                                    })
                                    .sum::<i64>();
                                let max_dist = cand
                                    .positions
                                    .iter()
                                    .map(|cand_i| dist[cand_i])
                                    .max()
                                    .unwrap();
                                max_dist * 100 + progress
                            })
                        })
                        .collect_vec();

                    if cands.is_empty() || s.len() as i64 >= min_result {
                        //dprintln!("Backtracking! {s:?}");
                        //backtrack
                        while let Some(Decision {
                            from,
                            taken,
                            mut remaining,
                        }) = s.pop()
                        {
                            if let Some(cand) = remaining.pop() {
                                cur = cand.positions.clone();
                                s.push(Decision {
                                    from,
                                    taken: cand,
                                    remaining,
                                });
                                continue 'outer;
                            }
                            cur = from;
                        }
                    } else {
                        let cand = cands.pop().unwrap();
                        s.push(Decision {
                            from: cur,
                            taken: cand.clone(),
                            remaining: cands,
                        });
                        cur = cand.positions;
                    }
                }
                println!("{region_i} done");

                min_result
            }
        })
        .product()
}
