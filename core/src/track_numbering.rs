// SPDX-FileCopyrightText: 2024-2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

use serde_derive::{Deserialize, Serialize};

/// A fixed new-type for track numbers and also an unbounded iterator over
/// track numbers (1, 2, 3, ..) which we generally use with ".zip
/// (TrackNumber(1))" to augment an iteration of tracks with track numbers. We
/// use this instead of a simple ".zip(1..)" statement to ensure that we
/// always iterate over the same type rather than some unknown type that rust
/// elides based on local context. We care about type stability also because
/// the track number might be used to compute hashes, and unstable types
/// would mean unstable hashes.
#[derive(Clone, Copy, Debug, Deserialize, Hash, PartialEq, Serialize)]
pub struct TrackNumber(pub u32);

#[derive(Clone, Copy, Debug)]
pub enum TrackNumbering {
    Arabic,
    ArabicDotted,
    ArabicPadded,
    Disabled,
    Hexadecimal,
    HexadecimalPadded,
    Roman,
    RomanDotted
}

impl TrackNumber {
    pub fn double_digit_zero_padded(&self) -> String {
        format!("{:02}", self.0)
    }

    pub fn format(&self, track_numbering: TrackNumbering) -> Option<String> {
        let number = self.0;

        match track_numbering {
            TrackNumbering::Arabic => Some(number.to_string()),
            TrackNumbering::ArabicDotted => Some(format!("{number}.")),
            TrackNumbering::ArabicPadded => Some(format!("{number:02}")),
            TrackNumbering::Disabled => None,
            TrackNumbering::Hexadecimal => Some(format!("0x{number:X}")),
            TrackNumbering::HexadecimalPadded => Some(format!("0x{number:02X}")),
            TrackNumbering::Roman => Some(TrackNumber::to_roman(number)),
            TrackNumbering::RomanDotted => Some(format!("{}.", TrackNumber::to_roman(number)))
        }
    }

    // Converts a number to a roman numeral, using standard "modern" style
    // roman numerals (i.e. with subtractive notation and in the range
    // 1-3999).
    fn to_roman(number: u32) -> String {
        let thousands = match number / 1000 {
            0 => "",
            1 => "M",
            2 => "MM",
            3 => "MMM",
            _ => panic!("Modern style roman numerals can only represent numbers up to 3999")
        };

        let hundreds = match (number % 1000) / 100 {
            0 => "",
            1 => "C",
            2 => "CC",
            3 => "CCC",
            4 => "CD",
            5 => "D",
            6 => "DC",
            7 => "DCC",
            8 => "DCCC",
            9 => "CM",
            _ => unreachable!()
        };

        let tens = match (number % 100) / 10 {
            0 => "",
            1 => "X",
            2 => "XX",
            3 => "XXX",
            4 => "XL",
            5 => "L",
            6 => "LX",
            7 => "LXX",
            8 => "LXXX",
            9 => "XC",
            _ => unreachable!()
        };

        let ones = match number % 10 {
            0 => "",
            1 => "I",
            2 => "II",
            3 => "III",
            4 => "IV",
            5 => "V",
            6 => "VI",
            7 => "VII",
            8 => "VIII",
            9 => "IX",
            _ => unreachable!()
        };

        format!("{thousands}{hundreds}{tens}{ones}")
    }
}

impl Display for TrackNumber {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Iterator for TrackNumber {
    type Item = TrackNumber;

    fn next(&mut self) -> Option<TrackNumber> {
        let before_incrementing = self.clone();

        self.0 += 1;

        Some(before_incrementing)
    }
}

impl TrackNumbering {
    pub const ALL_KEYS: [&'static str; 8] = [
        "arabic",
        "arabic-dotted",
        "arabic-padded",
        "disabled",
        "hexadecimal",
        "hexadecimal-padded",
        "roman",
        "roman-dotted"
    ];

    pub fn key(&self) -> &'static str {
        match self {
            TrackNumbering::Arabic => "arabic",
            TrackNumbering::ArabicDotted => "arabic-dotted",
            TrackNumbering::ArabicPadded => "arabic-padded",
            TrackNumbering::Disabled => "disabled",
            TrackNumbering::Hexadecimal => "hexadecimal",
            TrackNumbering::HexadecimalPadded => "hexadecimal-padded",
            TrackNumbering::Roman => "roman",
            TrackNumbering::RomanDotted => "roman-dotted"
        }
    }
}

impl Default for TrackNumbering {
    fn default() -> TrackNumbering {
        TrackNumbering::ArabicDotted
    }
}

impl TryFrom<&str> for TrackNumbering {
    type Error = ();

    fn try_from(key: &str) -> Result<TrackNumbering, ()> {
        match key {
            "arabic" => Ok(TrackNumbering::Arabic),
            "arabic-dotted" => Ok(TrackNumbering::ArabicDotted),
            "arabic-padded" => Ok(TrackNumbering::ArabicPadded),
            "disabled" => Ok(TrackNumbering::Disabled),
            "hexadecimal" => Ok(TrackNumbering::Hexadecimal),
            "hexadecimal-padded" => Ok(TrackNumbering::HexadecimalPadded),
            "roman" => Ok(TrackNumbering::Roman),
            "roman-dotted" => Ok(TrackNumbering::RomanDotted),
            _ =>  Err(())
        }
    }
}
