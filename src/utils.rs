use std::collections::HashMap;

pub const ANSWERS_FILE_PATH: &str = "inputs/answers.txt";

pub type ExpectedAnswers = HashMap<(u16, u8), (i64, Option<i64>)>;
pub type Solution = fn(&str) -> i64;

#[macro_export]
macro_rules! import_days {
    [$($mod: ident $(,)?),+] => {
        $(pub mod $mod;)+

        pub fn select_solution(year: u16, day: u8) -> Option<($crate::utils::Solution, $crate::utils::Solution)> {
            match format!("_{year}_{day:02}") {
                $( x if x == stringify!($mod) => Some(($mod::part1, $mod::part2)), )+
                _ => None,
            }
        }
    };
}

pub fn parse_answers_file() -> eyre::Result<ExpectedAnswers> {
    Ok(std::fs::read_to_string(ANSWERS_FILE_PATH)?
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut parts = l.split_whitespace();
            let y_d = parts
                .next()?
                .split_once('/')
                .and_then(|(y, d)| Some((y.parse().ok()?, d.parse().ok()?)))?;
            let first = parts.next()?.parse().ok()?;
            let second = parts.next().and_then(|p| p.parse().ok());

            Some((y_d, (first, second)))
        })
        .collect())
}
