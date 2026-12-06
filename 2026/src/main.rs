mod dbg;
mod exs;
mod generic;
mod prelude;
mod t01;
mod t02;
mod t03;
mod t04;
mod t05;
mod t06;

use crate::prelude::*;
use crate::generic::*;

fn main() -> anyhow::Result<()> {
    let task_num: usize = var_or!("TASK_NUM", "1");
    let part: usize = var_or!("PART", "1");
    let example: usize = var_or!("EXAMPLE", "0");
    println!(
        "{}",
        solve(
            task_num,
            part,
            if is_example() {
                ex_input(task_num, part, example)
            } else {
                read_input(task_num)?
            }
        )
    );
    Ok(())
}
