use crate::prelude::*;

#[allow(unused)]
pub fn solve_07(part: usize, input: String) -> i64 {
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    enum Expr {
        // K is at x
        At(String, Coord),
        // K is x from R
        From(String, Coord, String),
        // K is between L and R
        Between(String, String, String),
    }
    impl Expr {
        fn contained_by(&self, idents: &HashSet<String>) -> bool {
            match self {
                From(lhs, _, x) => idents.contains(lhs) || idents.contains(x),
                Between(lhs, x, y) => {
                    idents.contains(lhs) || idents.contains(x) || idents.contains(y)
                }
                _ => false,
            }
        }
        fn subidents<'a>(&'a self) -> Vec<&'a str> {
            match self {
                From(lhs, _, x) => vec![lhs, x],
                Between(lhs, x, y) => vec![lhs, x, y],
                At(lhs, _) => vec![lhs],
                _ => vec![],
            }
        }
    }
    use Expr::*;

    let mut dict: HashMap<_, HashSet<Expr>> = HashMap::new();
    macro_rules! insert {
        ($target:expr, $to_insert:expr) => {
            dict.entry($target).or_insert(hash![]).insert($to_insert);
        };
    }
    macro_rules! link {
        ($x:expr, $c:expr, $y:expr) => {
            if $x != $y {
                insert!($x.clone(), From($x.clone(), $c, $y.clone()));
                insert!($y.clone(), From($y.clone(), -$c, $x.clone()));
            }
        };
    }

    for line in Lines::parse(input) {
        let (k, rhs) = line.split_once(" is ").unwrap();
        let k = k.to_owned();
        match &rhs[..3] {
            "at " => {
                insert!(k.clone(), At(k.clone(), Coord::parse_str(&rhs[3..])));
            }
            "bet" => {
                let (l, r) = rhs["between ".len()..].split_once(" and ").unwrap();
                let (l, r) = (l.to_owned(), r.to_owned());
                let e = Between(k.clone(), l.clone(), r.clone());
                insert!(k, e.clone());
                insert!(l, e.clone());
                insert!(r, e);
            }
            _ => {
                let (coord, from) = rhs.split_once(" from ").unwrap();
                let coord = Coord::parse_str(coord);
                let from = from.to_owned();
                link!(k, coord, from);
            }
        };
    }
    let target = if part == 1 { "SHOVEL" } else { "X" }.to_owned();
    /*
        let ident_to_col: HashMap<_, _> = dict
            .values()
            .map(|s| s.iter().map(|e| e.subidents().into_iter()))
            .flatten()
            .flatten()
            .collect::<HashSet<_>>()
            .into_iter()
            .enumerate()
            .map(|(i, e)| (e.to_owned(), i))
            .collect();
        println!("{dict:?}\n\n\n{ident_to_col:?}\n\n\n");
        assert!(
            ident_to_col.values().copied().sorted().collect_vec()
                == (0..ident_to_col.len()).collect_vec()
        );
        let rows = dict.values().map(|s| s.len()).sum::<usize>() * 2;
        let cols = ident_to_col.len() * 2;
        println!("{rows}x{cols}");
        let mut m = na::DMatrix::<f64>::zeros(rows, cols);
        let mut b = na::DVector::<f64>::zeros(rows);

        for (i, e) in dict.values().map(|s| s.iter()).flatten().enumerate() {
            match e {
                At(ident, c) => {
                    m[(i * 2, ident_to_col[ident] * 2)] = 1 as f64;
                    b[i * 2] = c.x as f64;
                    m[(i * 2 + 1, ident_to_col[ident] * 2 + 1)] = 1 as f64;
                    b[i * 2 + 1] = c.y as f64;
                }
                From(x, c, y) => {
                    // x = y + c
                    m[(i * 2, ident_to_col[x] * 2)] = 1 as f64;
                    m[(i * 2, ident_to_col[y] * 2)] = -1 as f64;
                    b[i * 2] = c.x as f64;
                    m[(i * 2 + 1, ident_to_col[x] * 2 + 1)] = 1 as f64;
                    m[(i * 2 + 1, ident_to_col[y] * 2 + 1)] = -1 as f64;
                    b[i * 2 + 1] = c.y as f64;
                }
                Between(x, l, r) => {
                    // x = (l + r) / 2
                    // x = 1/2 l + 1/2 r
                    // x -1/2 l - 1/2 r = 0
                    m[(i * 2, ident_to_col[x] * 2)] = 1 as f64;
                    m[(i * 2, ident_to_col[l] * 2)] = -0.5;
                    m[(i * 2, ident_to_col[r] * 2)] = -0.5;
                    m[(i * 2 + 1, ident_to_col[x] * 2 + 1)] = 1 as f64;
                    m[(i * 2 + 1, ident_to_col[l] * 2 + 1)] = -0.5;
                    m[(i * 2 + 1, ident_to_col[r] * 2 + 1)] = -0.5;
                }
            }
        }
        println!("solving!");
        let a = m.svd(true, true).solve(&b, 1e-13).unwrap();

        println!(
            "{a}\n\n{},{}",
            a[ident_to_col[&target] * 2],
            a[ident_to_col[&target] * 2 + 1]
        );
        0
    }
    */
    macro_rules! solved {
        ($target:expr) => {
            dict[$target].len() == 1 && matches!(dict[$target].iter().next(), Some(At(_, _)))
        };
    }
    macro_rules! froms {
        ($target:expr) => {
            dict[$target]
                .iter()
                .filter(|e| matches!(e, From(_, _, _)))
                .cloned()
                .collect_vec()
        };
    }
    macro_rules! bets {
        ($target:expr) => {
            dict[$target]
                .iter()
                .filter(|e| matches!(e, Between(_, _, _)))
                .cloned()
                .collect_vec()
        };
    }

    let mut epoch = 0;
    loop {
        epoch += 1;
        println!("transitive closure epoch {epoch}");
        let exprs: usize = dict.values().map(|s| s.len()).sum();

        for ident in dict.keys().cloned().collect_vec() {
            for e in bets!(&ident) {
                let Between(k, mut l, mut r) = e else {
                    continue;
                };
                if k != ident {
                    continue;
                }
                macro_rules! badoing {
                    () => {
                        // k = (l + r) / 2
                        // therefore: 2k = l + r, so
                        // l = 2k - r
                        // r = 2k - l
                        for e in froms!(&l) {
                            let From(_, c, lprim) = e else { continue };
                            if solved!(&lprim) {
                                continue;
                            }

                            // l = r + c
                            // therefore r = l - c
                            if lprim == r {
                                // therefore k = (r + c + r) / 2, so k = r + c/2
                                link!(k, c / 2, r);
                                // therefore k = (l + l - c) / 2 so k = l - c /2
                                link!(l, c / 2, k);
                            }
                            // l = k + c
                            // therefore k = l - c
                            if lprim == k {
                                // therefore k = (k + c + r) / 2, so 2k = k + c + r so k = c + r
                                link!(k, c, r);
                                // therefore r = 2l - 2c - l = l - 2c
                                link!(l, c * 2, r);
                            }
                        }
                    };
                }
                badoing!();
                (l, r) = (r, l);
                badoing!();
            }

            for e in froms!(&ident) {
                let From(_, c, mid) = e else {
                    continue;
                };
                for e in froms!(&mid) {
                    let From(_, cprim, far) = e else {
                        continue;
                    };
                    link!(ident, c + cprim, far);
                }
            }
        }
        let exprs2: usize = dict.values().map(|s| s.len()).sum();
        if exprs == exprs2 {
            break;
        }
    }

    fn eval(
        ident: String,
        dict: &mut HashMap<String, HashSet<Expr>>,
        seen: &mut HashSet<String>,
    ) -> Option<Coord> {
        if !dict.contains_key(&ident) {
            panic!("key {ident} not found");
        }
        macro_rules! solve {
            ($target:expr, $value:expr) => {
                dict.insert($target.clone(), hash![At($target, $value)]);
            };
        }
        if let Some(result) = get_coord_from_cache(ident.clone()) {
            solve!(ident, result);
            return Some(result);
        }
        let exprs = dict[&ident]
            .clone()
            .into_iter()
            .filter(|e| !e.contained_by(seen))
            .collect_vec();
        println!("{}{ident} -> {exprs:?}", " ".repeat(seen.len()));
        seen.insert(ident.clone());
        let mut result = None;
        for e in exprs {
            match e {
                At(k, c) => {
                    result = Some(c);
                }
                From(k, c, x) => {
                    let Some(xres) = eval(x, dict, seen) else {
                        continue;
                    };

                    result = Some(c + xres);
                }
                Between(k, a, b) => {
                    if ident == k {
                        let Some(a) = eval(a, dict, seen) else {
                            // eval(b, dict, seen);
                            continue;
                        };
                        let Some(b) = eval(b, dict, seen) else {
                            continue;
                        };
                        result = Some((a + b) / 2);
                    } else {
                        let (a, b) = if ident == a { (a, b) } else { (b, a) };
                        let Some(k) = eval(k, dict, seen) else {
                            // eval(a, dict, seen);
                            continue;
                        };
                        let Some(b) = eval(b, dict, seen) else {
                            continue;
                        };
                        result = Some(k * 2 - b);
                    }
                }
            }
        }
        seen.remove(&ident);
        if let Some(result) = result {
            println!("{}{ident} ===> {result:?}", " ".repeat(seen.len() + 1));
            save_coord_to_cache(ident.clone(), result);
            solve!(ident, result);
        } else {
            println!("{}{ident} bailing!", " ".repeat(seen.len() + 1));
        }
        result
    }

    let mut epoch = 0;
    let mut changed = true;
    while !solved!(&target) && changed {
        epoch += 1;
        println!("epoch {epoch}");
        changed = false;
        for ident in dict.keys().cloned().collect_vec() {
            if solved!(&ident) {
                continue;
            }
            if let Some(solvable_expr) = dict[&ident]
                .iter()
                .filter(|expr| expr.subidents().iter().all(|subident| solved!(*subident)))
                .next()
                .cloned()
            {
                dict.insert(ident.clone(), hash![solvable_expr]);
                println!("changed {ident}");
                eval(ident, &mut dict, &mut HashSet::new());
                changed = true;
            }
        }
    }

    for ident in dict.keys() {
        println!("{ident}: {:?}", dict[ident]);
    }

    panic!("{:?}", eval(target, &mut dict, &mut HashSet::new()));
}
