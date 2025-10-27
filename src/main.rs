#[macro_use]
extern crate tracing;

mod solutions;
pub(crate) mod utils;

use std::path::PathBuf;

use clap::Parser;
use color_eyre::config::HookBuilder;
use color_eyre::owo_colors::OwoColorize as _;
use eyre::Context as _;
use eyre::ContextCompat as _;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::solutions::select_solution;
use crate::utils::Solution;

#[derive(Debug, Parser)]
pub struct Cli {
    year: u16,
    day: u8,
    part: Option<u8>,

    #[arg(short, long, default_value_t = false)]
    bench: bool,
    input_file: Option<PathBuf>,
}

fn main() -> eyre::Result<()> {
    install_helpers()?;

    let cli = Cli::parse();

    let answers = crate::utils::parse_answers_file()?;
    let input = std::fs::read_to_string(
        cli.input_file
            .clone()
            .unwrap_or_else(|| format!("inputs/{}/{}.txt", cli.year, cli.day).into()),
    )
    .context("read input file")?;

    let (pt1, pt2) = select_solution(cli.year, cli.day).context("year/day problem doesn't exist")?;
    let (expected_pt1, expected_pt2) = answers
        .get(&(cli.year, cli.day))
        .map(|(a, b)| (Some(*a), *b))
        .unwrap_or((None, None));

    if cli.part.is_none_or(|pt| pt == 1) {
        run_single_part(&cli, &input, pt1, 1, expected_pt1);
    }

    if cli.part.is_none_or(|pt| pt == 2) {
        run_single_part(&cli, &input, pt2, 2, expected_pt2);
    }

    Ok(())
}

fn run_single_part(cli: &Cli, input: &str, f: Solution, part: u8, expected: Option<i64>) {
    info!("Running solution of {}/{}#part{part}...", cli.year, cli.day);
    let answer = f(input);

    match expected {
        Some(expected) if expected == answer => info!(answer = %answer.bold(), expected = %expected.dimmed(), "\t┗ "),
        Some(expected) if expected != answer => {
            warn!(answer = %answer.bold(), expected = %expected.dimmed(), "\t┗ ");
            return; // There's no reason to run a benchmark of a broken algorithm.
        }
        _ => info!(answer = %answer.bold(), "\t┗ "),
    }

    if cli.bench {
        info!("\t┗ Benchmark results: {}", easybench::bench(|| f(input)));
    }
}

fn install_helpers() -> eyre::Result<()> {
    let (panic_hook, eyre_hook) = HookBuilder::default().into_hooks();

    eyre_hook.install()?;
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(std::io::stderr)
                .without_time()
                .with_ansi(true),
        )
        .init();

    let default_panic = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("{}", panic_hook.panic_report(info));
        default_panic(info);
    }));

    Ok(())
}
