// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt::{Display, Formatter};

#[derive(Clone, Copy, Debug)]
pub struct OkaPercent(pub f32);

#[derive(Clone, Copy, Debug)]
pub struct OkcPercent(pub f32);

#[derive(Clone, Copy, Debug)]
pub struct OkhDegrees(pub f32);

#[derive(Clone, Copy, Debug)]
pub struct OklPercent(pub f32);

#[derive(Debug)]
pub struct Oklch {
    pub l: OklPercent,
    pub c: OkcPercent,
    pub h: OkhDegrees,
    pub a: Option<OkaPercent>
}

#[derive(Debug)]
pub struct ThemeOklch {
    pub bg_1: Oklch,
    pub bg_2: Oklch,
    pub bg_3: Oklch,
    pub bg_acc: Oklch,
    pub bg_mg: Oklch,
    pub fg_1: Oklch,
    pub fg_1_focus_var: &'static str,
    pub fg_1_veil: Oklch,
    pub fg_2: Oklch,
    pub fg_3: Oklch,
    pub fg_3_focus_var: &'static str,
    pub fg_acc: Oklch,
    pub fg_mg: Oklch,
    pub mg: Oklch,
    pub mg_acc: Oklch
}

impl Display for OkaPercent {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Display for OkcPercent {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Display for OkhDegrees {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Display for OklPercent {
    fn fmt(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

impl Oklch {
    pub fn alpha(&self, a: OkaPercent) -> Oklch {
        Oklch {
            l: self.l,
            c: self.c,
            h: self.h,
            a: Some(a)
        }
    }

    pub fn chroma(&self, c: OkcPercent) -> Oklch {
        Oklch {
            l: self.l,
            c,
            h: self.h,
            a: self.a
        }
    }

    pub fn css(&self) -> String {
        let l = &self.l;
        let c = &self.c;
        let h = &self.h;

        match &self.a {
            Some(a) => format!("oklch({l}% {c}% {h} / {a}%)"),
            None => format!("oklch({l}% {c}% {h})")
        }
    }

    pub fn hue(&self, h: OkhDegrees) -> Oklch {
        Oklch {
            l: self.l,
            c: self.c,
            h,
            a: self.a
        }
    }

    pub fn lch(
        l: OklPercent,
        c: OkcPercent,
        h: OkhDegrees
    ) -> Oklch {
        Oklch {
            l,
            c,
            h,
            a: None
        }
    }

    pub fn lcha(
        l: OklPercent,
        c: OkcPercent,
        h: OkhDegrees,
        a: OkaPercent
    ) -> Oklch {
        Oklch {
            l,
            c,
            h,
            a: Some(a)
        }
    }
}
