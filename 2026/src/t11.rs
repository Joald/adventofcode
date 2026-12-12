#[allow(unused)]
use crate::prelude::*;

#[allow(unused)]
pub fn solve_11(part: usize, input: String) -> i64 {
    enum BExpr {
        Plus(i64),
        Minus(i64),
    }
    enum IfExpr {
        IfGt(i64, BExpr),
        IfLt(i64, BExpr),
    }
    enum Expr {
        If(IfExpr),
        B(BExpr),
    }
    use BExpr::*;
    use Expr::*;
    use IfExpr::*;
    let ifgtp = |i, a| If(IfGt(i, Plus(a)));
    let ifgtm = |i, a| If(IfGt(i, Minus(a)));
    let ifltp = |i, a| If(IfLt(i, Plus(a)));
    let ifltm = |i, a| If(IfLt(i, Minus(a)));

    let exprs =
        Lines::parse(input)
            .into_iter()
            .map(|line| match line.split(" ").collect_vec()[..] {
                [_, _, "acc", "+", rhs] => B(Plus(rhs.parse().unwrap())),
                [_, _, lhs, "-", "acc"] => B(Minus(lhs.parse().unwrap())),
                [_, _, "acc", "+", rhs, "if", "acc", "<", cond] => {
                    ifltp(cond.parse().unwrap(), rhs.parse().unwrap())
                }
                [_, _, "acc", "+", rhs, "if", "acc", ">", cond] => {
                    ifgtp(cond.parse().unwrap(), rhs.parse().unwrap())
                }
                [_, _, lhs, "-", "acc", "if", "acc", ">", cond] => {
                    ifgtm(cond.parse().unwrap(), lhs.parse().unwrap())
                }
                [_, _, lhs, "-", "acc", "if", "acc", "<", cond] => {
                    ifltm(cond.parse().unwrap(), lhs.parse().unwrap())
                }
                _ => todo!(),
            });
    if part == 1 {
        let mut reg = 2026;
        for e in exprs {
            macro_rules! ev {
                ($e:expr) => {
                    match $e {
                        Plus(x) => reg += x,
                        Minus(x) => reg = x - reg,
                    }
                };
            };
            match e {
                B(b) => ev!(b),
                If(IfGt(x, b)) => {
                    if reg > x {
                        ev!(b)
                    }
                }
                If(IfLt(x, b)) => {
                    if reg < x {
                        ev!(b)
                    }
                }
            }
        }
        reg
    } else {
        let mut solutions = vec![2026];
        solutions.reserve_exact(1 << 36);
        let mut new_sols = vec![];
        new_sols.reserve_exact(1 << 36);
        for (i, e) in exprs.enumerate().rev() {
            print!("\n{i}: {} solutions", solutions.len());
            match e {
                B(Plus(x)) => {
                    for i in solutions.iter_mut() {
                        *i -= x;
                    }
                    continue;
                }
                B(Minus(x)) => {
                    for i in solutions.iter_mut() {
                        *i = x - *i;
                    }
                    continue;
                }
                If(IfGt(cond, Plus(x))) => {
                    for i in solutions.iter().copied() {
                        let modified = i - x;
                        if i <= cond {
                            // pass through the original value without modification
                            new_sols.push(i);
                        }
                        if modified > cond {
                            new_sols.push(modified)
                        }
                    }
                }
                If(IfLt(cond, Plus(x))) => {
                    for i in solutions.iter().copied() {
                        let modified = i - x;
                        if i >= cond {
                            // pass through the original value without modification
                            new_sols.push(i);
                        }
                        if modified < cond {
                            new_sols.push(modified)
                        }
                    }
                }
                If(IfGt(cond, Minus(x))) => {
                    for i in solutions.iter().copied() {
                        let modified = x - i;
                        if i <= cond {
                            // pass through the original value without modification
                            new_sols.push(i);
                        }
                        if modified > cond {
                            new_sols.push(modified)
                        }
                    }
                }
                If(IfLt(cond, Minus(x))) => {
                    for i in solutions.iter().copied() {
                        let modified = x - i;
                        if i >= cond {
                            // pass through the original value without modification
                            new_sols.push(i);
                        }
                        if modified < cond {
                            new_sols.push(modified)
                        }
                    }
                }
            }
            print!(" -> {} solutions, ", new_sols.len());
            new_sols.sort();
            new_sols.dedup();
            print!("{} after dedup", new_sols.len());
            std::mem::swap(&mut solutions, &mut new_sols);
            new_sols.clear();
        }
        dprintln!("{solutions:?}");
        solutions.len() as i64
    }
}
