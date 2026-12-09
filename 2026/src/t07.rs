use crate::prelude::*;

#[allow(unused)]
pub fn solve_07(part: usize, input: String) -> i64 {
    #[derive(Debug, Clone)]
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
                From(lhs, _, x) => vec![x],
                Between(lhs, x, y) => vec![lhs, x, y],
                _ => vec![],
            }
        }
    }
    use Expr::*;

    let mut dict = HashMap::new();
    macro_rules! insert {
        ($target:expr, $to_insert:expr) => {
            dict.entry($target).or_insert(vec![]).push($to_insert);
        };
    }
    for line in Lines::parse(input) {
        let (k, rhs) = line.split_once(" is ").unwrap();
        let k = k.to_owned();
        match &rhs[..3] {
            "at " => {
                dict.insert(k.clone(), vec![At(k.clone(), Coord::parse_str(&rhs[3..]))]);
            }
            "bet" => {
                let (l, r) = rhs["between ".len()..].split_once(" and ").unwrap();
                let (l, r) = (l.to_owned(), r.to_owned());
                let e = Between(k.clone(), l.clone(), r.clone());
                insert!(k, e.clone());
                insert!(l, e.clone());
                insert!(r, e.clone());
            }
            _ => {
                let (coord, from) = rhs.split_once(" from ").unwrap();
                let coord = Coord::parse_str(coord);
                let from = from.to_owned();
                insert!(k.clone(), From(k.clone(), coord, from.clone()));
                insert!(from.clone(), From(from, -coord, k));
            }
        };
    }
    let target = if part == 1 { "SHOVEL" } else { "X" }.to_owned();
    macro_rules! solved {
        ($target:expr) => {
            matches!(dict[$target][..], [At(_, _)])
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

    for ident in dict.keys().cloned().collect_vec() {
        for e in bets!(&ident) {
            let Between(k, l, r) = e else {
                continue;
            };
            if k != ident {
                continue;
            }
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
                if lprim == r {
                    // TODO check indents?
                    // therefore k = (r + c + r) / 2, so k = l + c/2
                    insert!(k.clone(), From(k.clone(), c / 2, r.clone()));
                    // therefore r = 2k - r - c, so 2r = 2k - c, so r = k - c/2
                    insert!(r.clone(), From(r.clone(), -c / 2, k.clone()));
                }
                // l = k + c
                if lprim == k {
                    todo!();
                }
            }
            for e in froms!(&r) {
                let From(_, c, rprim) = e else { continue };
                if solved!(&rprim) {
                    continue;
                }

                if rprim == l {
                    insert!(k.clone(), From(k.clone(), c / 2, l.clone()));
                    insert!(l.clone(), From(l.clone(), c / 2, k.clone()));
                }
                if rprim == k {
                    todo!();
                }
            }
            //          for e in froms!(&k) {
            //              let From(c, kprim)
            //          }
        }
    }

    fn eval(
        ident: String,
        dict: &mut HashMap<String, Vec<Expr>>,
        seen: &mut HashSet<String>,
    ) -> Option<Coord> {
        if !dict.contains_key(&ident) {
            panic!("key {ident} not found");
        }
        if let Some(result) = get_coord_from_cache(ident.clone()) {
            dict.insert(ident.clone(), vec![At(ident, result)]);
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
            dict.entry(ident.clone())
                .insert_entry(vec![At(ident, result)]);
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
                dict.insert(ident.clone(), vec![solvable_expr]);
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
