use anyhow::Context;

use crate::exs::*;
use aoc_macros::days;
days!(uses);

pub fn read_input(task_num: usize) -> anyhow::Result<String> {
    let path = format!("tasks/{:0>2}/input.txt", task_num);
    let mut contents = std::fs::read_to_string(path.clone())
        .with_context(|| format!("Reading input from {path}"))?;
    if contents.ends_with("\n") {
        contents.pop();
    }
    Ok(contents)
}

pub fn read_example(task_num: usize, part: usize, example_num: usize) -> anyhow::Result<String> {
    let path = format!("tasks/{task_num:0>2}/example_{part}_{example_num}.txt");
    let mut contents = std::fs::read_to_string(path.clone())
        .with_context(|| format!("Reading input from {path}"))?;
    if contents.ends_with("\n") {
        contents.pop();
    }
    Ok(contents)
}

pub fn ex_input(task_num: usize, part: usize, example_num: usize) -> String {
    if let Ok(input) = read_example(task_num, part, example_num) {
        return input;
    } else if let Ok(input) = read_example(task_num, 1, example_num) {
        // also try day 1 if day 2 is the same
        return input;
    }

    let inps = days!(inps);

    let t = &inps[task_num - 1];
    let mut input = if t.len() > 1 { t[part - 1] } else { t[0] }.to_string();
    if input.ends_with("\n") {
        input.pop();
    }
    input
}

pub fn solve(task_num: usize, part: usize, input: String) -> i64 {
    let tasks = days!(tasks);
    tasks[task_num - 1](part, input)
}
