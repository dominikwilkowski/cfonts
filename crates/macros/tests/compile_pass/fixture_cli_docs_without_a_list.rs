//! Docs that list no names: the screens have no slot to fill and are the text the macro laid out

use cfonts_macros::cli_docs;

/// The enum `cli_docs!` writes its lookups for, at the path cfonts gives it
mod cli {
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Args {
		Next,
		Version,
	}
}

use cli::Args;

cli_docs! {
	name: "fixture",
	tagline: "A command line for the test",
	synopsis: ["*fixture* <_text_>"],
	description: ["Use `--next` to start another block"],
	options: {
		Next => {
			flags: ["next", "n"],
			title: "Start the next block",
			values: "`<text>`",
			examples: ["fixture one --next two"],
		},
		Version => {
			flags: ["version", "v"],
			title: "Print the version and exit",
			examples: ["fixture --version"],
		},
	},
	environment: {},
	examples: {},
}

fn main() {
	assert!(VALUE_NAMES.is_empty());

	// with no slot to fill, the filled screens are the text the macro laid out
	assert_eq!(HELP_PLAIN, PLAIN.text);
	assert_eq!(HELP_STYLED, STYLED.text);
	assert!(HELP_PLAIN.starts_with("NAME\n    fixture — A command line for the test\n"));

	// and a block sits where the macro laid it out
	assert_eq!(
		Args::Next.help(false),
		concat!(
			"    --next, -n\n",
			"        Start the next block\n",
			"\n",
			"        Possible arguments:\n",
			"            <text>\n",
			"\n",
			"        Examples:\n",
			"            $ fixture one --next two",
		)
	);
	assert_eq!(
		Args::Version.help(false),
		concat!(
			"    --version, -v\n",
			"        Print the version and exit\n",
			"\n",
			"        Examples:\n",
			"            $ fixture --version",
		)
	);
	assert_eq!(
		Args::Version.help(true),
		concat!(
			"    \x1B[32m\x1B[40m--version\x1B[39m\x1B[49m, \x1B[32m\x1B[40m-v\x1B[39m\x1B[49m\n",
			"        \x1B[1mPrint the version and exit\x1B[0m\n",
			"\n",
			"        Examples:\n",
			"            \x1B[1m$\x1B[0m fixture --version",
		)
	);
	assert_eq!(Args::parse("n"), Some((Args::Next, true)));
}
