use anyhow::{Ok, Result};
use std::env::args;

mod day1;
mod day2;

fn main() -> Result<()> {
    let args: Vec<String> = args().collect();

    let day: usize = if args.len() > 1 && args[1].parse::<usize>().is_ok() {
        args[1].parse().unwrap()
    } else {
        1
    };
    let test = args.iter().any(|e| e == "-t");
    if test {
        println!("running with test data");
    }

    match day {
        1 => day1::run(test)?,
        2 => day2::run(test)?,
        _ => unreachable!(),
    };

    Ok(())
}
