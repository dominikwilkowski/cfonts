//! A line of names that takes every column of the screen: 80 columns fit, the 81 of the failing case beside it do not

use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Args {
		Size,
	}
}

use cli::Args;

/// A type with five names that take 80 columns on the value indent, as many as the screen has
struct Sizes;

impl Sizes {
	const FULL: [&'static str; 5] = ["fourteenwide01", "fourteenwide02", "fourteenwide03", "ninewide4", "ninewide5"];
}

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--size` to pick one"],
	options: {
		Size => {
			flags: ["size", "s"],
			title: "Pick a size",
			values: Sizes::FULL,
			examples: ["fixture hello --size fourteenwide01"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {
	let line = "            fourteenwide01, fourteenwide02, fourteenwide03, ninewide4, ninewide5";

	assert_eq!(line.len(), 80);
	assert!(Args::Size.help(false).contains(&format!("        Possible arguments:\n{line}\n\n        Examples:")));
}
