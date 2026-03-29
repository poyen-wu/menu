use clap::Parser;
use console::{Key, Term};
use std::error::Error;
use std::io::{BufRead, Write};

#[derive(Parser, Debug)]
#[command(version, about = "Interactive CLI picker", long_about = None)]
struct Cli {
    /// Enable an "Other..." option that prompts for a custom value
    #[arg(long)]
    allow_other: bool,

    /// Title shown above the list
    title: String,

    /// One or more list items
    #[arg(required = true, num_args = 1..)]
    items: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();

    let mut choices = cli.items.clone();
    let other_index = if cli.allow_other {
        choices.push("Other...".to_string());
        Some(choices.len() - 1)
    } else {
        None
    };

    let mut term = Term::stderr();
    let n = choices.len();
    let mut selected: usize = 0;

    draw_menu(&term, &cli.title, &choices, selected)?;

    loop {
        match term.read_key()? {
            Key::ArrowUp => {
                if selected > 0 {
                    selected -= 1;
                    term.clear_last_lines(n + 1)?;
                    draw_menu(&term, &cli.title, &choices, selected)?;
                }
            }
            Key::ArrowDown => {
                if selected < n - 1 {
                    selected += 1;
                    term.clear_last_lines(n + 1)?;
                    draw_menu(&term, &cli.title, &choices, selected)?;
                }
            }
            Key::Enter => {
                if other_index == Some(selected) {
                    // Clear the "Other..." line and let user type in place
                    term.move_cursor_up(1)?;
                    term.clear_line()?;
                    write!(term, "❯ ")?;
                    term.flush()?;
                    let mut input = String::new();
                    std::io::stdin().lock().read_line(&mut input)?;
                    let value = input.trim_end().to_string();
                    // Clean up: clear the menu and print the result
                    term.clear_last_lines(n + 1)?;
                    println!("{value}");
                    return Ok(());
                } else {
                    let value = choices[selected].clone();
                    term.clear_last_lines(n + 1)?;
                    println!("{value}");
                    return Ok(());
                }
            }
            _ => {}
        }
    }
}

fn draw_menu(term: &Term, title: &str, items: &[String], selected: usize) -> Result<(), Box<dyn Error>> {
    term.write_line(&format!("? {title}"))?;
    for (i, item) in items.iter().enumerate() {
        if i == selected {
            term.write_line(&format!("❯ {item}"))?;
        } else {
            term.write_line(&format!("  {item}"))?;
        }
    }
    Ok(())
}