// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Ordering;
use std::ops::RangeInclusive;

pub struct Emission {
    pub content: String,
    pub line_range: Option<RangeInclusive<u32>>
}

pub struct Emitter {
    emissions: Vec<Emission>,
}

impl Emission {
    pub fn new(
        content: impl Into<String>,
        line_range: Option<RangeInclusive<u32>>
    ) -> Emission {
        Emission {
            content: content.into(),
            line_range
        }
    }
}

impl Emitter {
    /// Return the final manifest content (consumes the emitter)
    pub fn emit(mut self) -> String {
        // Sort emissions with known line numbers to the top (using their line
        // numbers as ordering)
        self.emissions.sort_by(|a, b|
            if let Some(a_line_range) = &a.line_range {
                if let Some(b_line_range) = &b.line_range {
                    // We know the previous line ranges corresponding with
                    // these emissions, so we simply sort ascending by that
                    a_line_range.start().cmp(&b_line_range.start())
                } else {
                    // We sort the emission with a known line range to the top
                    Ordering::Less
                }
            } else {
                if let Some(b_line_range) = &b.line_range {
                    // We sort the emission with no known line range to the bottom
                    Ordering::Greater
                } else {
                    let a_line_count = a.content.lines().count();
                    let b_line_count = b.content.lines().count();

                    // We sort the emission with fewer lines to the top
                    a_line_count.cmp(&b_line_count)
                }
            }
        );

        let mut output = String::new();

        let mut last_line_count_option: Option<usize> = None;
        let mut last_line_range_option: Option<RangeInclusive<u32>> = None;

        if let Some(first_emission) = self.emissions.first() {
            if let Some(line_range) = &first_emission.line_range {
                if *line_range.start() > 1 {
                    // The first emission in the manifest previously was
                    // placed after the first line, so we re-create this
                    // spacing at the start of the document
                    output.push_str(&"\n".repeat(*line_range.start() as usize - 1));
                }
            }
        }

        let mut peekable_iter = self.emissions.iter().peekable();

        while let Some(emission) = peekable_iter.next() {
            output.push_str(&emission.content);

            // If there is another emission ahead, we determine and insert
            // appropriate spacing between this and the next emission before
            // moving on.
            if let Some(next_emission) = peekable_iter.peek() {
                if let Some(line_range) = &emission.line_range {
                    if let Some(next_line_range) = &next_emission.line_range {
                        let line_break_count = next_line_range.start() - line_range.end();

                        // The previous line range for both the previous and
                        // current emission is known, so we restore the same
                        // amount of line breaks they previously had.
                        output.push_str(&"\n".repeat(line_break_count as usize));
                    } else {
                        let line_count = 1 + line_range.end() - line_range.start();
                        let next_line_count = next_emission.content.lines().count();

                        if line_count > 1 || next_line_count > 1 {
                            // Either the current or next emission spans more
                            // than one line, we seperate both with an empty
                            // line
                            output.push_str("\n\n");
                        } else {
                            // Both the current and next emissions are single
                            // line emissions so we put them in direct
                            // succession
                            output.push_str("\n");
                        }
                    }
                } else {
                    let line_count = emission.content.lines().count();
                    let next_line_count = next_emission.content.lines().count();

                    if line_count > 1 || next_line_count > 1 {
                        // Either the current or next emission spans more
                        // than one line, we seperate both with an empty
                        // line
                        output.push_str("\n\n");
                    } else {
                        // Both the current and next emissions are single
                        // line emissions so we put them in direct
                        // succession
                        output.push_str("\n");
                    }
                }
            }
        }

        output
    }

    pub fn new() -> Emitter {
        Emitter {
            emissions: Vec::new()
        }
    }

    pub fn register(
        &mut self,
        content: impl Into<String>,
        line_range: Option<RangeInclusive<u32>>
    ) {
        let emission = Emission::new(content.into(), line_range);
        self.emissions.push(emission);
    }
}
