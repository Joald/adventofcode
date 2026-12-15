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
        let mut solutions = IntervalSet::default();
        solutions.add(2026, 2026);
        let mut new_sols = IntervalSet::default();
        for (i, e) in exprs.enumerate().rev() {
            dprint!("\n{i}: {} solutions", solutions.len());
            match e {
                B(Plus(x)) => {
                    for (i, m) in solutions.s {
                        new_sols.s.insert((i - x, m));
                    }
                }
                B(Minus(x)) => {
                    for (i, m) in solutions.s {
                        new_sols.s.insert((x - i, -m));
                    }
                }
                If(IfGt(cond, Plus(x))) => {
                    for (l, r) in solutions.into_intervals() {
                        let (ml, mr) = (l - x, r - x);
                        if r <= cond {
                            // pass through the original value without modification
                            new_sols.add(l, r);
                        } else if l <= cond {
                            new_sols.add(l, cond);
                        }
                        if cond < ml {
                            new_sols.add(ml, mr);
                        } else if cond < mr {
                            new_sols.add(cond + 1, mr);
                        }
                    }
                }
                If(IfLt(cond, Plus(x))) => {
                    for (l, r) in solutions.into_intervals() {
                        let (ml, mr) = (l - x, r - x);
                        if l >= cond {
                            // pass through the original value without modification
                            new_sols.add(l, r);
                        } else if r >= cond {
                            new_sols.add(cond, r);
                        }
                        if mr < cond {
                            new_sols.add(ml, mr);
                        } else if ml < cond {
                            new_sols.add(ml, cond - 1);
                        }
                    }
                }
                If(IfGt(cond, Minus(x))) => {
                    for (l, r) in solutions.into_intervals() {
                        let (mr, ml) = (x - l, x - r);
                        if r <= cond {
                            // pass through the original value without modification
                            new_sols.add(l, r);
                        } else if l <= cond {
                            new_sols.add(l, cond);
                        }
                        if cond < ml {
                            new_sols.add(ml, mr);
                        } else if cond < mr {
                            new_sols.add(cond + 1, mr);
                        }
                    }
                }
                If(IfLt(cond, Minus(x))) => {
                    for (l, r) in solutions.into_intervals() {
                        let (mr, ml) = (x - l, x - r);
                        if l >= cond {
                            // pass through the original value without modification
                            new_sols.add(l, r);
                        } else if r >= cond {
                            new_sols.add(cond, r);
                        }
                        if mr < cond {
                            new_sols.add(ml, mr);
                        } else if ml < cond {
                            new_sols.add(ml, cond - 1);
                        }
                    }
                }
            }
            dprint!(" -> {} intervals", new_sols.len());
            solutions = new_sols;
            new_sols = IntervalSet::default();
        }
        dprintln!("\n{solutions}");
        solutions.into_intervals().map(|(x, y)| y - x + 1).sum()
    }
}
