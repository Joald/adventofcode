use crate::prelude::*;

#[allow(unused)]
pub fn solve_07(part: usize, input: String) -> i64 {
    #[derive(Debug, Clone)]
    enum Expr {
        At(Coord),
        From(Coord, String),
        Between(String, String),
        RBetween(String, String),
    }
    impl Expr {
        fn contained_by(&self, idents: &HashSet<String>) -> bool {
            match self {
                From(_, x) => idents.contains(x),
                Between(x, y) => idents.contains(x) || idents.contains(y),
                RBetween(x, y) => idents.contains(x) || idents.contains(y),
                _ => false,
            }
        }
        fn subidents<'a>(&'a self) -> Vec<&'a str> {
            match self {
                From(_, x) => vec![x],
                Between(x, y) => vec![x, y],
                RBetween(x, y) => vec![x, y],
                _ => vec![],
            }
        }
    }
    use Expr::*;

    let mut dict = HashMap::new();
    for line in Lines::parse(input) {
        let (x, rhs) = line.split_once(" is ").unwrap();
        match &rhs[..3] {
            "at " => {
                dict.insert(x.to_owned(), vec![At(Coord::parse_str(&rhs[3..]))]);
            }
            "bet" => {
                let (l, r) = rhs["between ".len()..].split_once(" and ").unwrap();
                dict.entry(x.to_owned())
                    .or_insert(vec![])
                    .push(Between(l.to_owned(), r.to_owned()));
                dict.entry(l.to_owned())
                    .or_insert(vec![])
                    .push(RBetween(x.to_owned(), r.to_owned()));
                dict.entry(r.to_owned())
                    .or_insert(vec![])
                    .push(RBetween(x.to_owned(), l.to_owned()));
            }
            _ => {
                let (coords, from) = rhs.split_once(" from ").unwrap();
                dict.entry(x.to_owned())
                    .or_insert(vec![])
                    .push(From(Coord::parse_str(coords), from.to_owned()));
                dict.entry(from.to_owned())
                    .or_insert(vec![])
                    .push(From(-Coord::parse_str(coords), x.to_owned()));
            }
        };
    }
    let target = if part == 1 { "SHOVEL" } else { "X" }.to_owned();
    macro_rules! solved {
        ($target:expr) => {
            matches!(dict[$target][..], [At(_)])
        };
    }
    macro_rules! froms {
        ($target:expr) => {
            dict[$target]
                .iter()
                .filter(|e| matches!(e, From(_, _)))
                .cloned()
                .collect_vec()
        };
    }
    macro_rules! bets {
        ($target:expr) => {
            dict[$target]
                .iter()
                .filter(|e| matches!(e, Between(_, _)))
                .cloned()
                .collect_vec()
        };
    }
    macro_rules! insert {
        ($target:expr, $to_insert:expr) => {
            dict.get_mut($target).unwrap().push($to_insert);
        };
    }

    for k in dict.keys().cloned().collect_vec() {
        for e in bets!(&k) {
            let Between(l, r) = e else {
                continue;
            };
            for e in froms!(&l) {
                let From(c, lprim) = e else { continue };
                if solved!(&lprim) {
                    continue;
                }
                if lprim == r {
                    insert!(&k, From(c / 2, r.clone()));
                    insert!(&r, From(c / 2, k.clone()));
                }
                if lprim == k {
                    todo!();
                }
            }
            for e in froms!(&r) {
                let From(c, rprim) = e else { continue };
                if rprim == l && !solved!(&rprim) {
                    insert!(&k, From(c / 2, l.clone()));
                    insert!(&l, From(c / 2, k.clone()));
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
            dict.insert(ident, vec![At(result)]);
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
                At(c) => {
                    result = Some(c);
                }
                From(c, x) => {
                    let Some(xres) = eval(x, dict, seen) else {
                        continue;
                    };

                    result = Some(c + xres);
                }
                Between(a, b) => {
                    let Some(a) = eval(a, dict, seen) else {
                        // eval(b, dict, seen);
                        continue;
                    };
                    let Some(b) = eval(b, dict, seen) else {
                        continue;
                    };
                    result = Some((a + b) / 2);
                }
                RBetween(x, a) => {
                    let Some(x) = eval(x, dict, seen) else {
                        // eval(a, dict, seen);
                        continue;
                    };
                    let Some(a) = eval(a, dict, seen) else {
                        continue;
                    };
                    result = Some(x * 2 - a);
                }
            }
        }
        seen.remove(&ident);
        if let Some(result) = result {
            println!("{}{ident} ===> {result:?}", " ".repeat(seen.len() + 1));
            save_coord_to_cache(ident.clone(), result);
            dict.entry(ident).insert_entry(vec![At(result)]);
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
