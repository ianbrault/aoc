/*
** build.rs
*/

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::PathBuf;

use quote::{format_ident, quote};

type Puzzle = (usize, usize);

fn read_directory(path: &PathBuf) -> impl Iterator<Item = fs::DirEntry> {
    fs::read_dir(path)
        .unwrap()
        .into_iter()
        .map(|entry| entry.unwrap())
}

fn parse_os_str(s: Option<&OsStr>) -> String {
    s.unwrap().to_str().unwrap().to_string()
}

fn parse_puzzle_year(entry: &fs::DirEntry) -> Option<usize> {
    let file_name = parse_os_str(entry.path().file_name());
    if entry.metadata().unwrap().is_dir() && file_name.starts_with("aoc") {
        Some(file_name["aoc".len()..].parse().unwrap())
    } else {
        None
    }
}

fn parse_puzzle_day(entry: &fs::DirEntry) -> Option<usize> {
    let file_stem = parse_os_str(entry.path().file_stem());
    let extension = parse_os_str(entry.path().extension());
    if entry.metadata().unwrap().is_file() && file_stem.starts_with("day") && extension == "rs" {
        Some(file_stem["day".len()..].parse().unwrap())
    } else {
        None
    }
}

fn gather_puzzles(directory: PathBuf) -> Vec<Puzzle> {
    let mut puzzles = Vec::new();
    for entry in read_directory(&directory) {
        if let Some(year) = parse_puzzle_year(&entry) {
            for subentry in read_directory(&entry.path()) {
                if let Some(day) = parse_puzzle_day(&subentry) {
                    puzzles.push((year, day));
                }
            }
        }
    }
    puzzles.sort();
    puzzles
}

fn generate_router_module(puzzles: Vec<Puzzle>) -> PathBuf {
    let puzzle_count = puzzles.len();
    let puzzle_array_items = puzzles
        .iter()
        .map(|&(year, day)| quote! { (#year, #day) })
        .collect::<Vec<_>>();

    let mut match_arms = Vec::new();
    for &(year, day) in puzzles.iter() {
        let year_ident = format_ident!("aoc{}", year);
        let day_ident = format_ident!("day{}", day);
        match_arms
            .push(quote! { (#year, #day) => crate::puzzles::#year_ident::#day_ident::solve, });
    }

    let module_body = quote! {
        pub const PUZZLE_COUNT: usize = #puzzle_count;
        pub const PUZZLES: [(usize, usize); PUZZLE_COUNT] = [#(#puzzle_array_items),*];
        pub fn get_puzzle_solver(year: usize, day: usize) -> fn(String) -> crate::types::Solution {
            match (year, day) {
                #(#match_arms)*
                _ => unreachable!("missing puzzle solver for {} day {}", year, day)
            }
        }
    };

    let path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("router.rs");
    let syntax_tree = syn::parse2(module_body).unwrap();
    fs::write(&path, prettyplease::unparse(&syntax_tree)).unwrap();
    path
}

fn main() {
    let input_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("puzzles");
    let puzzles = gather_puzzles(input_directory);
    let module_path = generate_router_module(puzzles);
    println!(
        "cargo::rustc-env=PUZZLE_ROUTER_PATH={}",
        module_path.to_string_lossy()
    );
}
