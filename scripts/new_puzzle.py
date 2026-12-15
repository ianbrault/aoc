#!/usr/bin/env python3
# scripts/new_puzzle.py

import argparse
import dataclasses
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEMPLATES = pathlib.Path(__file__).resolve().parent / "templates"


@dataclasses.dataclass
class Puzzle:
    year: int
    day: int


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Create new AOC puzzle files")
    parser.add_argument("year", nargs="?", type=int)
    parser.add_argument("day", nargs="?", type=int)
    parser.add_argument("-n", "--new-year", action="store_true")
    return parser.parse_args()


def gather_puzzles() -> list[Puzzle]:
    puzzles = []
    puzzles_root = ROOT / "src" / "puzzles"
    for item in puzzles_root.iterdir():
        if item.is_dir() and item.name.startswith("aoc"):
            year = int(item.name[len("aoc") :])
            for subitem in (puzzles_root / item).iterdir():
                if (
                    subitem.is_file()
                    and subitem.name.startswith("day")
                    and subitem.name.endswith(".rs")
                ):
                    day = int(subitem.name[len("day") : -len(".rs")])
                    puzzles.append(Puzzle(year, day))
    return puzzles


def next_puzzle(
    puzzles: list[Puzzle], year: int | None, day: int | None, new_year: bool
) -> Puzzle:
    if year is not None and day is not None:
        next = Puzzle(year, day)
        if next in puzzles:
            raise ValueError(f"Puzzle {year} day {day} already exists")
    else:
        max_year = max(puzzle.year for puzzle in puzzles)
        max_day = max(puzzle.day for puzzle in puzzles)
        if new_year:
            next = Puzzle(max_year + 1, 1)
        else:
            next = Puzzle(max_year, max_day + 1)
    return next


def generate_source_file(path: pathlib.Path, template: pathlib.Path, **kwargs):
    contents = template.read_text().format(**kwargs)
    path.write_text(contents)


def generate_source_files(puzzles: list[Puzzle], next_puzzle: Puzzle):
    all_puzzles = puzzles + [next_puzzle]

    years = sorted(set(puzzle.year for puzzle in all_puzzles))
    year_modules = "\n".join(f"pub mod aoc{year};" for year in years)
    puzzle_mod_path = ROOT / "src" / "puzzles" / "mod.rs"
    puzzle_mod_template = TEMPLATES / "puzzle_module.template.rs"
    generate_source_file(
        puzzle_mod_path, puzzle_mod_template, year_modules=year_modules
    )

    for year in years:
        year_folder = ROOT / "src" / "puzzles" / f"aoc{year}"
        year_folder.mkdir(exist_ok=True)

        days = sorted(set(puzzle.day for puzzle in all_puzzles if puzzle.year == year))
        day_modules = "\n".join(f"pub mod day{day};" for day in days)
        year_mod_path = year_folder / "mod.rs"
        year_mod_template = TEMPLATES / "year_module.template.rs"
        generate_source_file(
            year_mod_path, year_mod_template, year=year, day_modules=day_modules
        )

    puzzle_path = (
        ROOT / "src" / "puzzles" / f"aoc{next_puzzle.year}" / f"day{next_puzzle.day}.rs"
    )
    puzzle_template = TEMPLATES / "puzzle.template.rs"
    generate_source_file(
        puzzle_path, puzzle_template, year=next_puzzle.year, day=next_puzzle.day
    )

    subprocess.check_call(["cargo", "fmt"])

    input_folder = ROOT / "input" / str(next_puzzle.year)
    input_folder.mkdir(exist_ok=True)

    sample_folder = input_folder / "sample"
    sample_folder.mkdir(exist_ok=True)
    sample_input = sample_folder / f"{next_puzzle.day}.txt"
    sample_input.touch()

    full_folder = input_folder / "full"
    full_folder.mkdir(exist_ok=True)
    full_input = full_folder / f"{next_puzzle.day}.txt"
    full_input.touch()


def main():
    args = parse_args()
    puzzles = gather_puzzles()
    next = next_puzzle(puzzles, args.year, args.day, args.new_year)
    generate_source_files(puzzles, next)


if __name__ == "__main__":
    main()
    # try:
    #     main()
    # except KeyboardInterrupt:
    #     sys.exit("Ctrl+C received")
