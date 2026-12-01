use std::fmt::Display;
use std::fs::File;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const COOKIE: &str = include_str!(".aoc-cookie");
const YEAR: u32 = 2026;

pub struct PuzzleSource {
    content: String,
}

impl PuzzleSource {
    pub fn get_full_string(&self) -> String {
        self.content.clone()
    }

    pub fn get_lines(&self) -> Vec<String> {
        self.content.lines().map(|line| line.to_string()).collect()
    }
}

impl PuzzleSource {
    fn for_day(day_number: u8) -> Self {
        let input_path = Path::new("inputs").join(format!("input_{:02}.txt", day_number));

        if !input_path.exists() {
            if !input_path.parent().unwrap().exists() {
                println!(
                    "Creating input directory: {:?}",
                    input_path.parent().unwrap()
                );
                std::fs::create_dir_all(input_path.parent().unwrap())
                    .expect("Failed to create input directory");
            }

            println!("Downloading input file: {:?}", input_path);
            let mut file = File::create(&input_path).expect("Failed to create input file");
            reqwest::blocking::Client::new()
                .get(format!(
                    "https://adventofcode.com/{}/day/{}/input",
                    YEAR, day_number
                ))
                .header(
                    reqwest::header::COOKIE,
                    format!("session={}", COOKIE.trim()),
                )
                .send()
                .expect("Failed to fetch input")
                .copy_to(&mut file)
                .expect("Failed to write input to file");
        }

        assert!(
            input_path.exists(),
            "Input file should exist after download"
        );

        let full_string = std::fs::read_to_string(&input_path).expect("Failed to read input file");

        Self {
            content: full_string,
        }
    }
}

pub trait Day<const NUMBER: u8> {
    fn time<F, R>(&self, label: &str, f: F, loop_count: u128)
    where
        F: Fn() -> R,
        R: Display,
    {
        let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        println!("{}: {}", label, f());
        for _ in 1..loop_count {
            f();
        }
        let micros = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_micros()
            - start.as_micros();
        if loop_count > 1 {
            println!("{} µs ({} loops)", micros / loop_count, loop_count);
        } else {
            println!("{} µs", micros);
        }
    }

    fn evaluate(&self) {
        self.evaluate_averaged(false, 1);
    }

    fn evaluate_with_dummy(&self) {
        self.evaluate_averaged(true, 1);
    }

    fn evaluate_averaged(&self, dummy: bool, loop_count: u128) {
        println!("===== AOC {YEAR} / DAY {NUMBER:02} =====");
        let source: PuzzleSource = if dummy {
            PuzzleSource {
                content: self.dummy_data().to_string(),
            }
        } else {
            PuzzleSource::for_day(NUMBER)
        };

        self.time("Part 1", || self.part1(&source), loop_count);
        println!();
        self.time("Part 2", || self.part2(&source), loop_count);
    }

    fn part1(&self, source: &PuzzleSource) -> impl Display;
    fn part2(&self, source: &PuzzleSource) -> impl Display;

    fn dummy_data(&self) -> &str {
        panic!("No dummy data provided for this day");
    }
}
