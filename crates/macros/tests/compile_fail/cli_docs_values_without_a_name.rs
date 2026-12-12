use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	pub enum Args {
		Align,
	}
}

const NONE: [&str; 0] = [];

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
	options: {
		Align => {
			flags: ["align", "a"],
			title: "Align the output",
			values: NONE,
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
