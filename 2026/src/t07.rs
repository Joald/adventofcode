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
    println!("{dict:?}");
    fn eval(
        ident: String,
        dict: &mut HashMap<String, Vec<Expr>>,
        seen: &mut HashSet<String>,
    ) -> Option<Coord> {
        if !dict.contains_key(&ident) {
            panic!("key {ident} not found");
        }
        if let Some(result) = get_coord_from_cache(ident.clone()) {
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
                        continue;
                    };
                    let Some(b) = eval(b, dict, seen) else {
                        continue;
                    };
                    result = Some((a + b) / 2);
                }
                RBetween(a, b) => {
                    let Some(a) = eval(a, dict, seen) else {
                        continue;
                    };
                    let Some(b) = eval(b, dict, seen) else {
                        continue;
                    };
                    result = Some(b - a * 2);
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
    panic!(
        "{:?}",
        if part == 1 {
            eval("SHOVEL".to_owned(), &mut dict, &mut HashSet::new())
        } else {
            eval("SHOVEL".to_owned(), &mut dict, &mut HashSet::new())
        },
    );
}
