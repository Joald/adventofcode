#[allow(unused)]
pub const DEBUG: bool = aoc_common::var_or!("DEBUG", "0") == 1;
#[allow(unused)]
macro_rules! dprint {
    ($($arg:expr),+) => {
        if crate::dbg::DEBUG {
            eprint!($($arg),*);
        }
    };
}

#[allow(unused)]
macro_rules! dprintln {
    ($($arg:expr),+) => {
        if crate::dbg::DEBUG {
            eprintln!($($arg),*);
        }
    };
}

#[allow(unused)]
pub(crate) use dprint;
#[allow(unused)]
pub(crate) use dprintln;
