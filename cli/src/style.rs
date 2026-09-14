// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use anstyle::{AnsiColor, Color, Style};

const fn fg(ansi_color: AnsiColor) -> Style {
    Style::new()
        .fg_color(Some(Color::Ansi(ansi_color)))
}

pub const BLUE: Style = fg(AnsiColor::Blue);
pub const BRIGHT_BLACK: Style = fg(AnsiColor::BrightBlack);
pub const BRIGHT_YELLOW: Style = fg(AnsiColor::BrightYellow);
pub const GREEN: Style = fg(AnsiColor::Green);
pub const MAGENTA: Style = fg(AnsiColor::Magenta);
pub const RED: Style = fg(AnsiColor::Red);
pub const YELLOW: Style = fg(AnsiColor::Yellow);
