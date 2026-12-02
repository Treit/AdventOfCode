use std::io::{self, IsTerminal};
use std::time::Duration;

use aoc_runner::{Answers, Puzzle};
use comfy_table::presets::UTF8_HORIZONTAL_ONLY;
use comfy_table::{Cell, CellAlignment, Color, ContentArrangement, Table};

pub fn print_results(results: &[(&Puzzle, Answers, Duration)]) {
    let mut table = results_table(results);
    if !io::stdout().is_terminal()
        || std::env::var_os("NO_COLOR").is_some()
        || std::env::var("TERM").is_ok_and(|term| term == "dumb")
    {
        let width = table.width().unwrap_or(100);
        table.force_no_tty().set_width(width);
    }

    println!("{}", table.trim_fmt());
}

fn results_table(results: &[(&Puzzle, Answers, Duration)]) -> Table {
    let mut table = Table::new();
    table
        .load_preset(UTF8_HORIZONTAL_ONLY)
        .set_content_arrangement(ContentArrangement::DynamicFullWidth)
        .set_header([
            Cell::new("Problem").fg(Color::Grey),
            Cell::new("Part 1").fg(Color::Grey),
            Cell::new("Part 2").fg(Color::Grey),
            Cell::new("Solve Time")
                .fg(Color::Grey)
                .set_alignment(CellAlignment::Right),
        ]);
    table.style_text_only();
    if table.width().is_none() {
        table.set_width(100);
    }

    for (puzzle, answers, elapsed) in results {
        table.add_row([
            Cell::new(format!(
                "{} - {} - {}",
                puzzle.year, puzzle.day, puzzle.variant
            )),
            Cell::new(answers.part1.escape_debug()).fg(Color::Red),
            Cell::new(answers.part2.escape_debug()).fg(Color::Red),
            time_cell(*elapsed),
        ]);
    }

    let total = results.iter().map(|(_, _, elapsed)| elapsed).sum();
    table.add_row([
        Cell::new("Total").fg(Color::Grey),
        Cell::new(""),
        Cell::new(""),
        time_cell(total),
    ]);
    table
}

fn time_cell(elapsed: Duration) -> Cell {
    let digits = format!("{:.0}", elapsed.as_secs_f64() * 1e6);
    let mut formatted = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(digit);
    }
    formatted.push_str("\u{03bc}s");

    Cell::new(formatted)
        .fg(Color::Blue)
        .set_alignment(CellAlignment::Right)
}

#[cfg(test)]
mod tests {
    use aoc_runner::puzzles::REGISTRY;

    use super::*;

    #[test]
    fn results_show_answers_grouped_times_and_accumulated_total() {
        let results = [
            (
                &REGISTRY[0],
                Answers::new(112105312, 142554384),
                Duration::from_micros(1_234_567),
            ),
            (
                &REGISTRY[1],
                Answers::new(112105312, 142554384),
                Duration::from_micros(10_456),
            ),
        ];
        let mut table = results_table(&results);
        table.force_no_tty().set_width(100);
        let plain = table.trim_fmt();
        assert!(plain.starts_with('\u{2500}'));
        assert!(plain.contains("2015 - 1 - Original"));
        assert!(plain.contains("112105312"));
        assert!(plain.contains("142554384"));
        assert!(plain.contains("1,234,567\u{03bc}s"));
        assert!(plain.contains("10,456\u{03bc}s"));
        let total = plain.lines().find(|line| line.contains("Total")).unwrap();
        assert!(total.trim_end().ends_with("1,245,023\u{03bc}s"));
        assert!(!plain.contains('\u{1b}'));

        table.enforce_styling();
        let colored = table.trim_fmt();
        assert!(colored.contains("\u{1b}[38;5;9m112105312"));
        assert!(colored.contains("\u{1b}[38;5;12m1,245,023\u{03bc}s"));
    }

    #[test]
    fn narrow_tables_wrap_answers_and_escape_terminal_controls() {
        let results = [(
            &REGISTRY[0],
            Answers::new("1234567890".repeat(8), "one\n\u{1b}[31m"),
            Duration::from_micros(681),
        )];
        let mut table = results_table(&results);
        table.force_no_tty().set_width(55);
        let output = table.trim_fmt();
        assert!(output.lines().all(|line| line.chars().count() <= 55));
        assert!(!output.contains('\u{1b}'));
        assert!(output.contains("681\u{03bc}s"));
        table.set_width(160);
        assert!(table.trim_fmt().contains("\\n\\u{1b}[31m"));
    }
}
