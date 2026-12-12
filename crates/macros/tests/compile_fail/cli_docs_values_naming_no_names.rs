use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	pub enum Args {
		Align,
	}
}

/// A type whose `ALL` holds its values and no names, the const next to the one the docs mean
struct Align;

impl Align {
	const ALL: [u8; 3] = [0, 1, 2];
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
			values: Align::ALL,
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
