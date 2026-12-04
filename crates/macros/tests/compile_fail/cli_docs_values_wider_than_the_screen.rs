use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	pub enum Args {
		Align,
	}
}

/// A type with five names that take 81 columns on the value indent, one more than the screen has
struct Sizes;

impl Sizes {
	const WIDE: [&str; 5] = ["fourteenwide01", "fourteenwide02", "fourteenwide03", "fourteenwide04", "thirteenwide5"];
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
			values: Sizes::WIDE,
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
