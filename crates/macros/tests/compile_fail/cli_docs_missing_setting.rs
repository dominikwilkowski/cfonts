use cfonts_macros::cli_docs;

cli_docs! {
	tagline: "A command line for the test",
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

cli_docs! {
	name: "fixture",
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

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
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

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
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

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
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
		},
	},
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
		},
	},
	environment: {},
}

fn main() {}
