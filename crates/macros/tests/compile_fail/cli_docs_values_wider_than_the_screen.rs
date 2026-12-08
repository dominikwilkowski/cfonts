use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	pub enum Args {
		Align,
	}
}

/// A type with one name of 69 columns, which takes 81 on the value indent, one more than the screen has
struct Sizes;

impl Sizes {
	const WIDE: [&str; 1] = ["tencolumn1tencolumn2tencolumn3tencolumn4tencolumn5tencolumn6ninemore7"];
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
