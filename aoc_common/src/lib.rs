#![feature(btree_cursors)]

use core::panic;
use itertools::Itertools;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::ops::Bound;
use std::{marker::PhantomData, path::PathBuf};

#[macro_export]
macro_rules! var_or {
    ($var:literal, $or:literal) => {
        const_str::parse!(
            match option_env!($var) {
                Some(val) => val,
                None => $or,
            },
            usize
        )
    };
}

pub const fn is_example() -> bool {
    var_or!("EXAMPLE", "0") > 0
}

pub trait InputParser {
    type Res;
    fn parse(input: String) -> Self::Res;

    // Convenience wrapper provided for ergonomics if you're fine with copying.
    // You can always specialize a given type if no-clone performance is needed.
    // But in practice you'll probably need to allocate O(n) anyway.
    fn parse_str(input: &str) -> Self::Res {
        Self::parse(input.to_owned())
    }
}

pub struct Lines {}
impl InputParser for Lines {
    type Res = Vec<String>;
    fn parse(input: String) -> Vec<String> {
        input.split("\n").map(str::to_owned).collect()
    }
}

pub type CoordsResult = BTreeMap<i64, BTreeMap<i64, char>>;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coord {
    pub x: i64,
    pub y: i64,
}

impl std::fmt::Debug for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl std::ops::Add<Coord> for Coord {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Coord {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub<Coord> for Coord {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Coord {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Mul<i64> for Coord {
    type Output = Self;

    fn mul(self, rhs: i64) -> Self {
        Coord {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Div<i64> for Coord {
    type Output = Self;

    fn div(self, rhs: i64) -> Self {
        Coord {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl std::ops::Neg for Coord {
    type Output = Self;

    fn neg(self) -> Self {
        Coord {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl InputParser for Coord {
    type Res = Self;
    fn parse(input: String) -> Self {
        let (x, y) = input.split_once(",").unwrap();
        Coord {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }
}

impl Coord {
    pub fn as_pair(self) -> (i64, i64) {
        (self.x, self.y)
    }

    pub fn from_pair(p: (i64, i64)) -> Self {
        Coord { x: p.0, y: p.1 }
    }
}
pub fn pt(x: i64, y: i64) -> Coord {
    Coord { x, y }
}

pub struct Coords {}

#[derive(Default, Clone)]
pub struct CoordsDisplayOpts {
    pub highlight: Vec<Coord>,
}
impl Coords {
    /// (top left, bottom right)
    pub fn bounds(coords: &CoordsResult) -> (Coord, Coord) {
        let (min, minrow) = coords.first_key_value().unwrap();
        let (max, maxrow) = coords.last_key_value().unwrap();
        (
            pt(
                *min,
                *minrow
                    .first_key_value()
                    .expect("Coords::bounds: first row empty")
                    .0,
            ),
            pt(
                *max,
                *maxrow
                    .last_key_value()
                    .expect("Coords::bounds: last row empty")
                    .0,
            ),
        )
    }

    pub fn show(coords: &CoordsResult) -> String {
        Self::show_with_opts(coords, CoordsDisplayOpts::default())
    }

    pub fn show_with_opts(coords: &CoordsResult, opts: CoordsDisplayOpts) -> String {
        let (topleft, botright) = Coords::bounds(coords);
        assert!(coords.keys().copied().collect_vec() == (topleft.x..botright.x + 1).collect_vec());
        assert!({
            let rng = (topleft.y..botright.y + 1).collect_vec();
            coords
                .values()
                .all(|val| val.keys().copied().collect_vec() == rng)
        });
        let mut s = String::new();
        use colored::Colorize;
        for i in topleft.x..botright.x + 1 {
            for j in topleft.y..botright.y + 1 {
                if opts.highlight.contains(&pt(i, j)) {
                    s += &format!("{}", coords[&i][&j].to_string().red().on_white());
                } else {
                    s.push(coords[&i][&j]);
                }
            }
            s.push('\n');
        }
        s
    }
}
impl InputParser for Coords {
    type Res = CoordsResult;
    fn parse(input: String) -> Self::Res {
        Lines::parse(input)
            .iter()
            .enumerate()
            .map(|(x, l)| {
                let row = l.chars().enumerate().map(|(y, c)| (y as i64, c)).collect();
                (x as i64, row)
            })
            .collect()
    }
}

pub struct BinaryCoords {}

impl InputParser for BinaryCoords {
    /// Sparse map + bounds, counting # as present and . as absent
    type Res = (BTreeSet<(i64, i64)>, Coord, Coord);
    fn parse(input: String) -> Self::Res {
        let full = Coords::parse(input);
        let (min, max) = Coords::bounds(&full);
        (
            full.into_iter()
                .map(|(x, row)| {
                    row.into_iter()
                        .filter_map(move |(y, c)| if c == '#' { Some((x, y)) } else { None })
                })
                .flatten()
                .collect(),
            min,
            max,
        )
    }
}

pub struct Blocks {}
impl InputParser for Blocks {
    type Res = Vec<Vec<String>>;
    fn parse(input: String) -> Self::Res {
        input
            .split("\n\n")
            .map(|block| block.split("\n").map_into().collect_vec())
            .collect_vec()
    }
}

pub struct TwoBlocks<B1: InputParser, B2: InputParser> {
    marker1: PhantomData<B1>,
    marker2: PhantomData<B2>,
}
impl<B1: InputParser, B2: InputParser> InputParser for TwoBlocks<B1, B2> {
    type Res = (B1::Res, B2::Res);
    fn parse(input: String) -> Self::Res {
        let (b1, b2) = input
            .split_once("\n\n")
            .expect("TwoBlocks expects a \\n\\n in the input");
        (B1::parse(b1.to_owned()), B2::parse(b2.to_owned()))
    }
}

pub struct Ranges {}
impl InputParser for Ranges {
    type Res = Vec<(i64, i64)>;
    fn parse(input: String) -> Self::Res {
        Lines::parse(input)
            .into_iter()
            .map(|line| {
                let (part1, part2) = line
                    .split_once("-")
                    .expect("Ranges expects a \\d+-\\d+ format");
                (
                    part1
                        .parse::<i64>()
                        .expect("first part of range should be parsable as i64"),
                    part2
                        .parse::<i64>()
                        .expect("second part of range should be parsable as i64"),
                )
            })
            .collect_vec()
    }
}

pub struct CommaSeparated<T> {
    marker: PhantomData<T>,
}
impl<T: std::str::FromStr> InputParser for CommaSeparated<T>
where
    <T as std::str::FromStr>::Err: std::fmt::Debug,
{
    type Res = Vec<T>;
    fn parse(input: String) -> Self::Res {
        input
            .split(',')
            .map(|elem| {
                elem.parse::<T>()
                    .expect("CommaSeparated expects to be able to parse each item as T")
            })
            .collect_vec()
    }
}

pub struct ParsedLines<T: InputParser> {
    marker: PhantomData<T>,
}
impl<T: InputParser> InputParser for ParsedLines<T> {
    type Res = Vec<T::Res>;
    fn parse(input: String) -> Self::Res {
        Lines::parse(input)
            .into_iter()
            .map(|line| T::parse(line))
            .collect_vec()
    }
}

pub struct Numbers {}
impl InputParser for Numbers {
    type Res = Vec<i64>;
    fn parse(input: String) -> Self::Res {
        Lines::parse(input)
            .into_iter()
            .map(|line| {
                line.parse::<i64>()
                    .expect("Numbers expects all lines to be numeric")
            })
            .collect_vec()
    }
}

pub fn count_digits(mut x: i64) -> i64 {
    if x < 0 {
        panic!("Refusing to count digits of a negative number {x}");
    }
    if x == 0 {
        return 1;
    }
    let mut cnt = 0;
    while x != 0 {
        cnt += 1;
        x /= 10;
    }
    cnt
}

pub enum NeiDirs {
    BaseFour,
    Omni,
}

pub fn neis(x: i64, y: i64, coords: &CoordsResult, nei_dirs: NeiDirs) -> Vec<(i64, i64, char)> {
    let mut result = Vec::new();
    let base_four = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    let omni = [(-1, -1), (-1, 1), (1, -1), (1, 1)];
    let iter: Box<dyn Iterator<Item = (i64, i64)>> = match nei_dirs {
        NeiDirs::BaseFour => Box::new(base_four.into_iter()),
        NeiDirs::Omni => Box::new(base_four.into_iter().chain(omni.into_iter())),
    };
    for (xdelta, ydelta) in iter {
        let (xi, yi) = (x + xdelta, y + ydelta);
        coords.get(&xi).inspect(|col| {
            col.get(&yi).inspect(|val| {
                result.push((xi, yi, **val));
            });
        });
    }
    result
}

pub fn combine_digits(it: impl Iterator<Item = char>) -> Option<i64> {
    it.fold(None, |acc, ch| {
        Some(acc.unwrap_or(0) * 10 + (ch.to_digit(10).unwrap() as i64))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IntervalBoundType {
    First,
    Last,
}

impl std::ops::Neg for IntervalBoundType {
    type Output = Self;

    fn neg(self) -> Self {
        use IntervalBoundType::*;
        match self {
            First => Last,
            Last => First,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct IntervalSet {
    pub s: BTreeSet<(i64, IntervalBoundType)>,
}

impl IntervalSet {
    pub fn add(&mut self, first: i64, last: i64) {
        use IntervalBoundType::*;
        let mut cur = self.s.lower_bound_mut(Bound::Included(&(first, First)));
        match cur.peek_prev() {
            Some((_, First)) => {
                // easy case - we keep it open
            }
            Some((prev, Last)) if *prev == first - 1 => {
                // special case: previous one ends just as we start so gotta merge
                cur.remove_prev();
                // and now we keep open the one before prev
            }
            // otherwise we will be opening, so check if we aren't already
            prev => {
                assert!(prev.is_none_or(|(prev, m)| *m == Last && *prev < first + 1));
                match cur.peek_next() {
                    Some((next, First)) if *next == first => {}
                    _ => {
                        cur.insert_after((first, First))
                            .expect("bug when inserting first");
                    }
                }
                // now next() points to (first, First)
                assert_eq!(cur.next(), Some(&(first, First)));
            }
        }

        // we have the opening sorted, now clean up the middle
        assert!(
            cur.peek_prev()
                .is_some_and(|(prev, m)| *m == First && *prev <= first)
        );

        let mut last_deleted = None;
        while let Some((next, m)) = cur.peek_next()
            && *next <= last
        {
            if *next == last && *m == Last {
                return;
            }
            last_deleted = Some(*m);
            cur.remove_next();
        }

        // this needs to still be true after we clean up the middle
        assert!(
            cur.peek_prev()
                .is_some_and(|(prev, m)| *m == First && *prev <= first)
        );

        // special case - we can merge with [last+1;x]
        if let Some((next, m)) = cur.peek_next()
            && *next == last + 1
            && *m == First
        {
            cur.remove_next();
            assert!(
                cur.peek_next()
                    .is_some_and(|(next, m)| *m == Last && *next > last)
            );
            return;
        }

        match last_deleted {
            Some(First) => {
                // We deleted an opening, so there is a closing half to the right
                assert!(
                    cur.peek_next()
                        .is_some_and(|(next, m)| *m == Last && *next > last)
                );
                return;
            }
            Some(Last) => {
                // we can't expect anything will close to the right of us
                assert!(cur.peek_next().is_none_or(|(_, m)| *m == First));
                // so we need to insert!
            }
            None => {
                // We made sure that cur is open, but need to check if it closed
                if let Some((_, m)) = cur.peek_next()
                    && *m == Last
                {
                    // there is a closing guy
                    return;
                } else {
                    // we need to insert!
                }
            }
        }
        cur.insert_after((last, Last))
            .expect("bug when inserting first");
    }

    pub fn contains(&self, k: i64) -> bool {
        use IntervalBoundType::*;
        let l = self.s.lower_bound(Bound::Included(&(k, First)));
        let Some((ln, lm)) = l.peek_next() else {
            return false;
        };
        if let Some((lp, lpm)) = l.peek_prev()
            && *lp < k
            && *ln > k
        {
            return *lpm == First && *lm == Last;
        }
        let r = self.s.upper_bound(Bound::Included(&(k, Last)));
        let Some((rn, _)) = r.peek_prev() else {
            return false;
        };
        if *ln == k {
            return true;
        }
        if *rn == k {
            return true;
        }
        panic!("I don't want to think about this if I don't have to");
    }

    pub fn len(&self) -> usize {
        self.s.len()
    }

    pub fn into_intervals(self) -> impl Iterator<Item = (i64, i64)> {
        self.s
            .into_iter()
            .tuple_windows()
            .step_by(2)
            .map(|((x, _), (y, _))| (x, y))
    }
}

impl std::fmt::Display for IntervalSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use IntervalBoundType::*;
        write!(f, "{{")?;
        let mut first = true;
        for (i, m) in self.s.iter() {
            match *m {
                First => write!(f, "{}[{i};", if first { "" } else { ", " })?,
                Last => write!(f, "{i}]")?,
            }
            first = false;
        }
        write!(f, "}}")
    }
}

/// Caching

const CACHE_LOGGING: bool = var_or!("CACHE_LOGGING", "1") == 1;

macro_rules! cache_println {
    ($($arg:expr),+) => {
        if CACHE_LOGGING {
            println!($($arg),*);
        }
    };
}

fn get_cache_file(suff: &str) -> Option<PathBuf> {
    let part = var_or!("PART", "2");
    let task_num = var_or!("TASK_NUM", "1");

    let pwd = std::env::var("AOC_YEAR_DIR")
        .map(PathBuf::from)
        .unwrap_or(std::env::current_dir().expect("current dir to be accessible"))
        .canonicalize()
        .ok()?;
    let mut year_dir = if pwd.file_name().unwrap() == "src" {
        pwd.parent().expect("aoc source to not be in fs root")
    } else {
        &pwd
    }
    .to_owned();
    let aoc_dir = year_dir.parent().unwrap().file_name().unwrap().to_str();
    if std::env::var("AOC_YEAR_DIR").is_err()
        && aoc_dir != Some("adventofcode")
        && aoc_dir != Some("aoc")
    {
        panic!("Not in a year dir, avoiding pollution of random files!");
    }
    year_dir.push("cache");
    let mut cache_dir = year_dir;
    std::fs::DirBuilder::new()
        .recursive(true)
        .create(&cache_dir)
        .unwrap();
    cache_dir.push(format!(
        "cache_{task_num}_part{part}_{}{suff}.json",
        if is_example() { "ex" } else { "real" }
    ));
    let cache_file = cache_dir;
    Some(cache_file)
}

pub fn get_cached_line_result(line: usize) -> Option<i64> {
    match get_cached_val(line.to_string())? {
        Value::Number(val) => {
            cache_println!("Successfully found value {val} in cache");
            val.as_i64()
        }
        _ => None,
    }
}

pub fn get_coord_from_cache(key: String) -> Option<Coord> {
    match get_cached_val(key)? {
        Value::Array(mut arr) => {
            let y = arr.pop()?;
            let x = arr.pop()?;
            if !arr.is_empty() {
                return None;
            }
            match (x, y) {
                (Value::Number(x), Value::Number(y)) => {
                    let (x, y) = (x.as_i64()?, y.as_i64()?);
                    cache_println!("Successfully found value ({x}, {y}) in cache");
                    Some(Coord { x, y })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn get_cached_val(key: String) -> Option<Value> {
    if var_or!("SKIP_CACHE", "0") == 1 {
        return None;
    }
    let cache_file = get_cache_file(&key)?;
    cache_println!("Looking up cache @ {}", cache_file.display());
    if !cache_file.exists() {
        return None;
    }
    let contents = std::fs::read(cache_file).unwrap();
    let cache = serde_json::from_slice(&contents).ok()?;
    match cache {
        Value::Object(m) => m.get(&key).cloned(),
        _ => None,
    }
}
pub fn save_line_result_to_cache(line: usize, val: i64) {
    save_key_to_cache(line.to_string(), serde_json::json!(val))
}

pub fn save_coord_to_cache(key: String, val: Coord) {
    save_key_to_cache(key, serde_json::json!([val.x, val.y]))
}

pub fn save_key_to_cache(key: String, val: Value) {
    if var_or!("SKIP_CACHE", "0") == 1 {
        return;
    }
    let cache_file = get_cache_file(&key).unwrap();
    cache_println!("Caching {key} as {val} to {}", cache_file.display());
    if !cache_file.exists() {
        std::fs::write(&cache_file, "{}").unwrap();
    }
    let contents = std::fs::read(&cache_file).unwrap();
    let mut cache = serde_json::from_slice(&contents).unwrap();
    if let Value::Object(ref mut m) = cache {
        m.insert(key, val);
    }
    std::fs::write(cache_file, serde_json::to_string(&cache).unwrap()).unwrap();
    if var_or!("EXTRA_CACHE_LOGGING", "0") == 1 {
        cache_println!("Successfully written cache {cache}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use IntervalBoundType::*;

    #[test]
    fn test_interval_set_merge_adjacent() {
        let mut s = IntervalSet::default();
        s.add(1, 1);
        s.add(3, 3);
        s.add(2, 2);
        assert_eq!(s.s.first(), Some(&(1, First)));
        assert_eq!(s.s.last(), Some(&(3, Last)));
        assert_eq!(s.s.len(), 2);
    }

    #[test]
    fn test_interval_set_matches_naive() {
        for _ in 0..500 {
            let mut naive = std::collections::HashSet::new();
            let mut s = IntervalSet::default();
            for _ in 0..10000 {
                if s.s == BTreeSet::from([(-9999, First), (9999, Last)]) {
                    break;
                }
                let a = (rand::random::<i32>() % 10000) as i64;
                let b = (rand::random::<i32>() % 10000) as i64;
                let l = a.min(b);
                let r = a.max(b);
                eprintln!("Adding [{l};{r}] (\n{s}\nV");
                s.add(l, r);
                eprintln!("{s})");
                for i in l..r + 1 {
                    naive.insert(i);
                }
                for i in -10005..10005 {
                    let nres = naive.contains(&i);
                    let sres = s.contains(i);
                    if nres != sres {
                        eprintln!("difference on {i}: naive={nres}, ours={sres}");
                    }
                    assert_eq!(nres, sres);
                }
                for ((l, lm), (r, rm)) in s.s.iter().tuple_windows().step_by(2) {
                    assert!(*l <= *r);
                    assert!(*lm == IntervalBoundType::First);
                    assert!(*rm == IntervalBoundType::Last);
                }
            }
        }
    }
}
