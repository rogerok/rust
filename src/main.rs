//! Тонкая оболочка мастерской: флаги, ввод и вывод. Всё остальное в библиотеке.
use std::io::{self, BufRead};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut quiet = false;
    for flag in std::env::args().skip(1) {
        match flag.as_str() {
            "--version" => {
                println!("forge {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--quiet" => quiet = true,
            other => {
                eprintln!("неизвестный флаг: {other}");
                eprintln!("использование: forge [--quiet] [--version]");
                return ExitCode::from(2);
            }
        }
    }
    if !quiet {
        println!("{}", forge::greeting());
    }
    let mut state = forge::State::new();
    for line in io::stdin().lock().lines() {
        let line = line.expect("не удалось прочитать команду");
        let line = line.trim();
        if !line.is_empty() {
            println!("{}", forge::handle(&mut state, line));
        }
    }
    ExitCode::SUCCESS
}
