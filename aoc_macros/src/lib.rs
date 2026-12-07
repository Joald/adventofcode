//! Day-wiring macros: `days!(mods | uses | tasks | inps)` expands from the
//! `src/tNN.rs` stubs present, so 12-day and 25-day years share one wiring.
//! The day set is fixed per year (written by newyear); a hand-added stub
//! needs a `touch` of the invoking file to rewire (macro inputs don't
//! see files that didn't exist at expansion time).
use proc_macro::TokenStream;
use std::path::PathBuf;

fn day_numbers() -> Vec<u32> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
    let src_dir: PathBuf = [&manifest_dir, "src"].iter().collect();
    let entries = std::fs::read_dir(&src_dir).expect("read src/");
    let mut days = vec![];
    for entry in entries {
        let name = entry.expect("dir entry").file_name().into_string().expect("utf8 name");
        let Some(rest) = name.strip_prefix('t').and_then(|s| s.strip_suffix(".rs")) else {
            continue;
        };
        if rest.len() == 2 {
            if let Ok(n) = rest.parse::<u32>() {
                days.push(n);
            }
        }
    }
    if days.is_empty() {
        panic!("days!: no src/tNN.rs stubs (run newyear)");
    }
    days.sort_unstable();
    days
}

#[proc_macro]
pub fn days(input: TokenStream) -> TokenStream {
    let which = input.to_string();
    let which = which.trim();
    let days = day_numbers();
    let out = match which {
        "mods" => days
            .iter()
            .map(|n| format!("mod t{n:02};"))
            .collect::<Vec<_>>()
            .join("\n"),
        "uses" => days
            .iter()
            .map(|n| format!("use crate::t{n:02}::solve_{n:02};"))
            .collect::<Vec<_>>()
            .join("\n"),
        "tasks" => format!(
            "[{}]",
            days.iter()
                .map(|n| format!("solve_{n:02}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        "inps" => format!(
            "[{}]",
            days.iter()
                .map(|n| format!("vec![ex_input_{n}()]"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        _ => panic!("days!: expected mods|uses|tasks|inps, got `{which}`"),
    };
    out.parse().unwrap()
}
