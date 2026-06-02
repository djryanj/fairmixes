// SPDX-FileCopyrightText: 2026 Simon Repp
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::util::uid;

/// Most asset urls contain a deterministically random (= hashed) path
/// segment. Out of the box, a static default string is used as a seed
/// for hashing, which means that initially all urls remain stable
/// between deployments. Faircamp's configuration allows to either
/// override the seed manually (thereby keeping urls valid until a
/// different seed is set), or let it be automatically randomized on each
/// deployment, thereby invalidating all download asset urls on each
/// deployment.
#[derive(Clone, Debug)]
pub enum UrlSeed {
	Fixed(String),
	Random
}

impl UrlSeed {
	/// Commit to a salt used for site generation by cloning the fixed seed or
	/// generating a random one.
	pub fn to_salt(&self) -> String {
		match self {
			UrlSeed::Fixed(seed) => seed.clone(),
			UrlSeed::Random => uid()
		}
	}
}

impl From<&str> for UrlSeed {
	fn from(str_slice: &str) -> UrlSeed {
		if str_slice == "rotate" {
			UrlSeed::Random
		} else {
			UrlSeed::Fixed(str_slice.to_string())
		}
	}
}

impl Default for UrlSeed {
	fn default() -> UrlSeed {
        // Changing this default invalidates future generated urls for already
        // deployed faircamp sites that don't use an explicit seed (or seed
        // rotation) – don't change this if there is no significant reason.
		UrlSeed::Fixed(String::from(""))
	}
}
