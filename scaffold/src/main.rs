mod dbg;
mod exs;
mod generic;
mod prelude;

use aoc_macros::days;
use crate::prelude::*;
use crate::generic::*;

days!(mods);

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
