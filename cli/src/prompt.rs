// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::io;
use std::io::Write;

use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyModifiers};
use crossterm::terminal;

use crate::style::RED;

/// Asks for Enter/Escape confirmation from the user.
/// Err(()) indicates that the user aborted with Ctrl+C.
pub fn confirm_enter_escape() -> Result<bool, ()> {
    let mut stdout = io::stdout();

    stdout.flush().unwrap();

    terminal::enable_raw_mode().unwrap();

    let result = loop {
        match event::read().unwrap() {
            Event::Key(event) => {
                match event.code {
                    KeyCode::Char(c) => {
                        if event.modifiers.intersects(KeyModifiers::CONTROL) && c == 'c' {
                            break Err(());
                        }
                    }
                    KeyCode::Enter => break Ok(true),
                    KeyCode::Esc => break Ok(false),
                    _ => ()
                }
            }
            _ => ()
        }
    };

    terminal::disable_raw_mode().unwrap();

    print!("\n");
    stdout.flush().unwrap();

    result
}

pub fn confirm_y_n() -> Result<bool, ()> {
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => {
            let trimmed = input.trim();

            if trimmed == "" || trimmed.eq_ignore_ascii_case("y") {
                Ok(true)
            } else {
                Ok(false)
            }
        }
        Err(err) => {
            eprintln!("{RED}{err}{RED:#}");
            Err(())
        }
    }
}
