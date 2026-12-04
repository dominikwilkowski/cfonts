use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	pub enum Args {
		Align,
		Corner,
	}
}

/// A type whose names are single words
struct Align;

impl Align {
	const NAMES: [&str; 2] = ["left", "right"];
}

/// A type with a name of two words
struct Corner;

impl Corner {
	const NAMES: [&str; 2] = ["left", "top left"];
}

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
	options: {
		Align => {
			flags: ["align", "a"],
			title: "Align the output",
			values: Align::NAMES,
			examples: ["fixture hello --align left"],
		},
		Corner => {
			flags: ["corner", "c"],
			title: "Pick a corner",
			values: Corner::NAMES,
			examples: ["fixture hello --corner left"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
