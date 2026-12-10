use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use clap::{Parser, Subcommand};

mod day1;
mod day2;
mod day4;
mod day5;

#[derive(Subcommand)]
enum Day {
    Day1,
    Day2,
    Day4,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(short, long, value_name = "FILE", default_value("input"))]
    input: PathBuf,

    #[command(subcommand)]
    day: Day,
}

fn main() {
    let args = Cli::parse();

    let mut input = String::new();
    File::open(args.input)
        .expect("open")
        .read_to_string(&mut input)
        .expect("read");
    let lines = input.split_whitespace();

    match args.day {
        Day::Day1 => println!("{:?}", day1::day1(lines)),
        Day::Day2 => {
            println!("{:?}", day2::part1(input.trim()));
            println!("{:?}", day2::part2(input.trim()));
        }
        Day::Day4 => {
            println!("{:?}", day4::part1(lines.clone()));
            println!("{:?}", day4::part2(lines));
        }
    }
}
