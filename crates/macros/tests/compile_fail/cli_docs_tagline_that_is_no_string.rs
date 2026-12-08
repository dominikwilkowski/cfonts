use cfonts_macros::cli_docs;

cli_docs! {
	name: "fixture",
	tagline: fixture,
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
	options: {
		Align => {
			flags: ["align", "a"],
			title: "Align the output",
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
