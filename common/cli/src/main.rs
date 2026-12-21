use std::{fs::File, io::Read, path::PathBuf};

use anyhow::{Result, bail};
use clap::{Parser, builder::TypedValueParser};

#[derive(Parser)]
struct Args {
    #[arg(value_parser = clap::value_parser!(u16).try_map(|d| {
        ((1..=4).contains(&d) || (2024..=2026).contains(&d))
        .then_some(d)
        .ok_or("must be in range 1..=4 or 2024..=2026")
    }))]
    event_or_story: u16,

    #[arg(value_parser = clap::value_parser!(u8).range(1..=20))]
    quest: u8,

    #[arg(value_parser = clap::value_parser!(u8).range(1..=3))]
    part: u8,

    #[arg(short = 'n', long)]
    notes_file: Option<PathBuf>,
}

/// Trims newlines from the start and the end of the string.
///
/// Use this to get rid of empty lines at the beginning and the end of multi-line notes.
fn trim_newlines(s: &str) -> &str {
    s.trim_start_matches('\n').trim_end_matches('\n')
}

/// Maps the given year-day-part combination to the solution to execute.
fn map_to_solution(
    event_or_story: u16,
    quest: u8,
    part: u8,
) -> Option<Box<ec_common_router::Solution>> {
    ec_common_router::map_to_solution(event_or_story, quest, part)
}

/// Reads the entire notes as a string from the given file or stdin.
fn read_notes_to_string(notes_file: Option<PathBuf>, fallback_file: PathBuf) -> Result<String> {
    let mut buffer = String::new();

    let mut reader: Box<dyn Read> = if let Some(notes_file) = notes_file {
        eprintln!("Reading notes from file: {:?}", notes_file);
        Box::new(File::open(notes_file)?)
    } else if fallback_file.exists() {
        eprintln!("Reading notes from file: {:?}", fallback_file);
        Box::new(File::open(fallback_file)?)
    } else {
        eprintln!("Reading notes from stdin");
        Box::new(std::io::BufReader::new(std::io::stdin().lock()))
    };
    reader.read_to_string(&mut buffer)?;

    Ok(buffer)
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Retrieve the corresponding solution.
    let Some(solution) = map_to_solution(args.event_or_story, args.quest, args.part) else {
        bail!(
            "Solution {} not implemented for ec-{}-{}",
            args.part,
            args.event_or_story,
            args.quest,
        );
    };

    // Read the notes.
    let fallback_file = [
        args.event_or_story.to_string(),
        args.quest.to_string(),
        format!(
            "everybody_codes_e{}_q{:02}_p{}.txt",
            args.event_or_story, args.quest, args.part
        ),
    ]
    .into_iter()
    .collect::<PathBuf>();
    let notes = read_notes_to_string(args.notes_file, fallback_file)?;
    let notes = trim_newlines(&notes);

    // Run it and print the result.
    println!("{}", solution(notes)?);

    Ok(())
}
