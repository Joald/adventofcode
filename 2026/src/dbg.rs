#[allow(unused)]
pub const DEBUG: bool = match option_env!("DEBUG") {
    Some(s) => s.len() == 1 && s.as_bytes()[0] == b'1',
    None => false,
};

#[allow(unused)]
macro_rules! dprintln {
    ($($arg:expr),+) => {
        if crate::dbg::DEBUG {
            eprintln!($($arg),*);
        }
    };
}

#[allow(unused)]
pub(crate) use dprintln;
