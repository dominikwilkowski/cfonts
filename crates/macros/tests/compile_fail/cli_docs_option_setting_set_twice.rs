use cfonts_macros::cli_docs;

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
	options: {
		Align => {
			flags: ["align", "a"],
			flags: ["a"],
			title: "Align the output",
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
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
			title: "Align it again",
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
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
			scope: ["This will apply globally"],
			scope: ["And once more"],
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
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
			description: ["The output aligns within your terminal"],
			description: ["And once more"],
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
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
			values: "`left`, `right`",
			values: "`center`",
			examples: ["fixture hello --align center"],
		},
	},
	environment: {},
	examples: {},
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
			examples: ["fixture hello --align center"],
			examples: ["fixture hi --align right"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {}
