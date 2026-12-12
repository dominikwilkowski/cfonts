//! Documentation of all options for CLI help, error messages and man page
//!
//! `cli_docs!` compiles them into the help screen, the block of every option that an error message quotes,
//! the lookup from a flag spelling to its option, the long name an option prints as, and the man page
//!
//! The man page is committed as `crates/cfonts/cfonts.1`, a test makes sure drift is detected
//! After a change to the words, to the names of a list or to the version of the crate, `make man` writes it again
//!
//! The settings and their markers are listed in `crates/macros/src/cli/source.rs`
//! The options stand in the order of [`Args`](crate::cli::Args), which is the order the help prints them in
//! A list of `values` names the const that holds its names, such as `Font::NAMES`, so the docs hold no copy of a name
//! The macro cannot read that const, so it leaves a slot in the screen and in the man page,
//! and the compiler writes the names in:
//! a path that names no list of names, or a list that breaks a rule of the help, fails the build at that path
//!
//! what it expands to:
//! ```skip
//! mod fill { … }                                               // fills a screen with the names of its lists
//! use fill::Screen;
//! const STYLED: Screen = …;                                    // the styled screen, a slot where each list goes
//! const STYLED_BYTES: [u8; STYLED.length()] = STYLED.filled(); // ^ with the names in, filled while cfonts compiles
//! pub(crate) const HELP_STYLED: &str = …;                      // the help string with ANSI escape sequences
//! const PLAIN: Screen = …;                                     // the same three without styling
//! const PLAIN_BYTES: [u8; PLAIN.length()] = PLAIN.filled();
//! pub(crate) const HELP_PLAIN: &str = …;                       // ^ same but without styling for the NO_COLOR case
//! impl crate::cli::Args {
//!     pub(crate) fn parse(input: &str) -> Option<(Self, bool)> // the option, and whether it takes a value
//!     pub(crate) fn help(self, colored: bool) -> &'static str  // a slice of the screen string
//! }
//! impl ::std::fmt::Display for crate::cli::Args                // `Display` trait impl for each option
//!
//! #[cfg(test)]
//! const PAGE: Screen = …;                                      // the man page, a slot where each list goes
//! #[cfg(test)]
//! const PAGE_BYTES: [u8; PAGE.length()] = PAGE.filled();       // ^ with the names in, filled while cfonts compiles
//! #[cfg(test)]
//! pub(crate) const MAN: &str = …;                              // help in roff format as test against `cfonts.1`
//! #[cfg(test)]
//! pub(crate) const VERSION_SLOT: &str = "…";                   // the slot in `MAN` the version is written into
//! #[cfg(test)]
//! pub(crate) const DATE_SLOT: &str = "…";                      // ^ same for the day the page was written
//!
//! const VALUE_NAMES: [&[&str]; 5] = [&Align::NAMES, …];        // the names of every list, by the paths below
//! const _: () = (PLAIN).check(0);                              // one per list, the rules on its names
//! ```

use crate::{Align, Background, Color, Font, Text, Valign};
use cfonts_macros::cli_docs;

cli_docs! {
	name: "cfonts",
	tagline: "Sexy fonts for the console",
	synopsis: [
		"*cfonts* <_text_> [_options_] [*--next* <_text_> [_options_]]...",
		"*cfonts* *--stdin* [_options_] [*--next-stdin* [_options_]]...",
		"*cfonts* *--demo* [_options_]",
		"*cfonts* *--help*",
		"*cfonts* *--version*",
	],
	description: [
		"Render text as styled console art with colors",
		"Supply text as one argument",
		"(quoting it when it contains spaces or special characters)",
		"Use `--next` to start another text block",
		"Block-specific options apply to the current block,",
		"global options affect the whole output.",
		"If text is omitted, cfonts reads from piped standard input,",
		"or pass the `--stdin` or `--next-stdin` flag respectively.",
		"The `|` character within text starts a new line",
	],
	options: {
		// Global config
		Align => {
			flags: ["align", "a"],
			title: "Align the output horizontally",
			scope: ["This will apply globally"],
			description: ["The output aligns within the width of your terminal"],
			values: Align::NAMES,
			examples: [
				"cfonts hello --align center",
				"cfonts hello --align right --font tiny",
			],
		},
		Valign => {
			flags: ["valign", "y"],
			title: "Align the output vertically against another text block",
			scope: ["This will apply globally"],
			description: [
				"Blocks of different heights on one line meet at their top,",
				"their middle or their bottom row",
			],
			values: Valign::NAMES,
			examples: [
				r#"cfonts Big --next " small" --font tiny --valign bottom"#,
				r#"cfonts --valign middle Big --next " small" --font console"#,
			],
		},
		Spaceless => {
			flags: ["spaceless", "s"],
			title: "Remove the padding around the output",
			scope: ["This will apply globally"],
			description: ["Without it two empty lines pad the output above and below"],
			examples: [
				"cfonts hello --spaceless",
				"cfonts hello --spaceless --font console",
			],
		},
		MaxLength => {
			flags: ["max-length", "m"],
			title: "Limit the characters per line",
			scope: ["This will apply globally"],
			description: [
				"Text wraps onto the next line after this many characters",
				"`0` lifts this limit, your terminal width still wraps the output",
			],
			values: "`0`, `10`, `20`, `42`...",
			examples: [
				r#"cfonts "a long line of text" --max-length 10"#,
				r#"cfonts "a long line of text" --max-length 10 --word-wrap"#,
			],
		},
		Stdin => {
			flags: ["stdin"],
			title: "Read the text from stdin instead of passing it as an argument",
			scope: ["This will apply only to the first block"],
			description: ["A bare pipe into cfonts reads stdin without the flag"],
			examples: [
				"echo hello | cfonts --stdin",
				r#"echo "Hello " | cfonts --stdin --next World"#,
			],
		},
		RawMode => {
			flags: ["raw-mode", "r"],
			title: r"End lines with \r\n instead of \n",
			scope: ["This will apply globally"],
			description: ["For raw terminal modes and tools that expect Windows line ends"],
			examples: ["cfonts hello --raw-mode"],
		},
		IndependentGradient => {
			flags: ["independent-gradient", "i"],
			title: "Restart every gradient fresh on every line",
			scope: ["This will apply globally"],
			description: ["Without it a gradient ramps once across every line of the output"],
			examples: [
				r#"cfonts "line one|two" --colors red-blue --independent-gradient"#,
				r#"cfonts "one|2" --colors red:yellow:green --independent-gradient"#,
			],
		},

		// Block config
		Next => {
			flags: ["next", "n"],
			title: "Start the next text block",
			description: [
				"Font, colors, spacing and wrap options after it style that block only,",
				"blocks share one line and meet at the row `--valign` picks",
			],
			values: "`<text>`",
			examples: [
				"cfonts Hello --next world",
				r#"cfonts Logo -f chrome --next " v4" --font console --valign bottom"#,
			],
		},
		NextStdin => {
			flags: ["next-stdin"],
			title: "Start the next text block, filled from stdin",
			description: ["Font, colors, spacing and wrap options after it style that block only"],
			examples: [
				r#"echo " World" | cfonts Hello --next-stdin"#,
				r#"cat name.txt | cfonts "Hi " --next-stdin --font tiny"#,
			],
		},
		Font => {
			flags: ["font", "f"],
			title: "Set the font",
			scope: ["Applies to the current text block"],
			description: ["Every block can use its own font"],
			values: Font::NAMES,
			examples: [
				"cfonts hello --font chrome",
				r#"cfonts hello --font tiny --next " world" --font block"#,
			],
		},
		Color => {
			flags: ["colors", "c"],
			title: "Set the font colors or a gradient",
			scope: [
				"On the first text block this sets the colors for all blocks,",
				"after `--next` it colors only that block",
			],
			description: [
				"Colors can be specified as names or hex values like `#ff8800` or `#f80`",
				"`red,blue`       = one color per font slot",
				"`red-blue`       = a gradient",
				"`red:blue:green` = a transition through every stop",
				"A block with its own colors keeps them, a gradient set for",
				"all blocks steps over its columns and carries on after it",
			],
			values: Color::<Text>::NAMES,
			examples: [
				"cfonts hello --colors red,blue",
				"cfonts hello --colors red-blue",
				"cfonts hello --colors red:yellow:green",
				r#"cfonts Hi --colors red-blue --next " there" --colors system"#,
			],
		},
		Background => {
			flags: ["background", "b"],
			title: "Set the background color or a gradient",
			scope: ["This will apply globally"],
			description: [
				"Background colors can be specified as names",
				"or hex values like `#ff8800` or `#f80`, `system` paints nothing",
				"`red`            = one static background color",
				"`red-blue`       = a gradient background from the top downwards",
				"`red:blue:green` = a transition background through every stop",
			],
			values: Color::<Background>::NAMES,
			examples: [
				"cfonts hello --background blue",
				r##"cfonts hello --background "#222222""##,
				"cfonts hello --background red-blue",
				"cfonts hello --background red:yellow:green --spaceless",
			],
		},
		LetterSpacing => {
			flags: ["letter-spacing", "l"],
			title: "Set the space between letters",
			scope: ["Applies to the current text block"],
			description: ["`0` removes the gap the font puts between letters"],
			values: "`0`, `1`, `2`, `5`, `20`...",
			examples: [
				"cfonts hello --letter-spacing 2",
				"cfonts hello --letter-spacing 0 --font tiny",
			],
		},
		LineHeight => {
			flags: ["line-height", "z"],
			title: "Set the space between lines",
			scope: ["Applies to the current text block"],
			description: [
				"Text wraps automatically.",
				"The `|` character in the text starts a new line",
			],
			values: "`0`, `2`, `5`, `10`...",
			examples: [r#"cfonts "one|two" --line-height 3"#],
		},
		WordWrap => {
			flags: ["word-wrap", "w"],
			title: "Wrap whole words at the end of lines",
			scope: ["Applies to the current text block"],
			description: ["Without it a line breaks wherever the width runs out"],
			examples: [r#"cfonts "wrap whole words here" --word-wrap --max-length 12"#],
		},

		// CLI specific config
		Version => {
			flags: ["version", "v", "V"],
			title: "Print the version and exit",
			examples: ["cfonts --version"],
		},
		Demo => {
			flags: ["demo", "d"],
			title: "Print a demo of all fonts and exit",
			description: ["Colors and gradients apply to every font of the demo"],
			examples: [
				"cfonts --demo",
				"cfonts --demo --colors yellow",
				"cfonts --demo --colors red-blue --independent-gradient",
			],
		},
		Help => {
			flags: ["help", "h"],
			title: "Print this help and exit",
			examples: ["cfonts --help"],
		},
	},
	environment: {
		"FORCE_SIZE" => [
			"Set the layout width in terminal columns.",
			"Accepts decimal digits from `0` through `65535`",
			"`0` removes the canvas width limit; `--max-length` still applies",
			"Invalid values are ignored, `COLUMNS` is not read",
			"Otherwise use the measured terminal width fallback to `80` columns",
		],
		"FORCE_COLOR" => [
			"Override NO_COLOR and automatic color detection",
			"`0` or `false` = no ANSI output",
			"`1`          = true or an empty value: 16 colors",
			"`2`          = 256 colors",
			"`3`          = 24-bit color",
			"Integers above 3 also select 24-bit color",
			"Other values select 16 colors, values are case-sensitive",
		],
		"NO_COLOR" => [
			"A nonempty value disables colors and ANSI text styles",
			"An empty value is ignored, `FORCE_COLOR` takes precedence",
		],
		"Automatic color detection" => [
			"Terminal hints:",
			["`TERM`, `COLORTERM`, `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `TMUX`"],
			"CI hints",
			[
				"`CI`, `CI_NAME`, `TEAMCITY_VERSION`, `TF_BUILD`, `AGENT_NAME`,",
				"`APPVEYOR`, `BUILDKITE`, `CIRCLECI`, `DRONE`, `GITEA_ACTIONS`,",
				"`GITHUB_ACTIONS`, `GITLAB_CI`, `TRAVIS`",
			],
			"(Normally supplied by your terminal, multiplexer or CI)",
			"`FORCE_COLOR` and `NO_COLOR` take precedence over these hints",
		],
	},
	examples: {
		"the default font in the colors of your terminal" => ["cfonts hello"],
		"a font, static colors and alignment" => [
			r##"cfonts " hello world " -f grid -c red,"#45b3e0" -a right"##,
		],
		"a gradient over the output, a transition through three colors" => [
			"cfonts hello -c red-blue",
			"cfonts hello -c red:blue:red",
		],
		"a gradient that restarts on every line" => [
			r#"cfonts "line one|end" -c red-blue -ia center"#,
		],
		"a background behind every line, flat or ramping down" => [
			"cfonts hello -b blue",
			"cfonts hello -b red-blue",
		],
		"two blocks with their own fonts, meeting at the bottom" => [
			[
				r"cfonts --align center Logo --font chrome --colors red,green,yellow \",
				r#"--next "v1.2.0" --font console --valign bottom --colors white"#,
			],
		],
		"three blocks, the last one wraps whole words" => [
			[
				r#"cfonts hello -f tiny --next " world" -f block \"#,
				r#"--next "|Sexy fonts for the console\!" -f shade -w"#,
			],
		],
		"a gradient for all blocks that one block opts out of" => [
			r#"cfonts Hi -c red-blue --next " there" -c system --next " you""#,
		],
		"text from a pipe" => [
			"echo hello | cfonts",
			"cat notes.txt | cfonts -f tiny",
		],
		"every font at a glance" => ["cfonts --demo"],
	},
}

#[cfg(test)]
mod tests {
	use std::{env, fs, iter, panic};

	use super::*;
	use crate::{
		cli::{
			Args, CliBlockOptions, PROMPT_COLORED, PROMPT_PLAIN, ParseError, ParseState, VERSION,
			cli_parser::helpers::strip_styling,
		},
		color::{ANSI_BACKGROUND_RESET, ANSI_RESET, Value},
	};

	/// The man page as committed, beside the manifest so the published crate carries it
	const MAN_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/cfonts.1");

	/// The variable `make man` hands today's date over in
	const DATE_VARIABLE: &str = "CFONTS_MAN_DATE";

	/// The columns of the window the man page is written for
	const MAN_WIDTH: usize = 90;

	/// How far in `man` starts the text of a section, the width of every open `.RS` adds to it
	const MAN_MARGIN: usize = 5;

	/// The vocabulary of the command line, written a second time: every option with its long name and its short letters
	/// The docs above are the source, this table is what holds them to the spellings users type
	const SPELLINGS: [(Args, &str, &[&str]); 18] = [
		(Args::Align, "align", &["a"]),
		(Args::Valign, "valign", &["y"]),
		(Args::Spaceless, "spaceless", &["s"]),
		(Args::MaxLength, "max-length", &["m"]),
		(Args::Stdin, "stdin", &[]),
		(Args::RawMode, "raw-mode", &["r"]),
		(Args::IndependentGradient, "independent-gradient", &["i"]),
		(Args::Next, "next", &["n"]),
		(Args::NextStdin, "next-stdin", &[]),
		(Args::Font, "font", &["f"]),
		(Args::Color, "colors", &["c"]),
		(Args::Background, "background", &["b"]),
		(Args::LetterSpacing, "letter-spacing", &["l"]),
		(Args::LineHeight, "line-height", &["z"]),
		(Args::WordWrap, "word-wrap", &["w"]),
		(Args::Version, "version", &["v", "V"]),
		(Args::Demo, "demo", &["d"]),
		(Args::Help, "help", &["h"]),
	];

	/// Where roff puts the lines of the man page: whether it still wraps them, and how far in they start
	///
	/// It reads the requests and escapes the roff writer uses and stops at anything else,
	/// so what the writer learns is taught here first
	#[derive(Default)]
	struct Layout {
		/// Whether a line prints as it is written, which holds from `.nf` to `.fi`
		as_written: bool,

		/// The width of every `.RS` that is open, none where the request names no width
		indents: Vec<Option<usize>>,

		/// The column `.in` moves the lines to, until a bare `.in` hands them back to the margin
		moved: Option<usize>,

		/// The `.TP` that is open, as the width its lines sit behind the margin, none where the request names none
		hang: Option<Option<usize>>,

		/// Whether the tag of that `.TP` is still to come, the tag itself sits at the margin
		tag: bool,
	}

	impl Layout {
		/// The column every line of a page ends at, in the order of its lines
		fn page(page: &str) -> Vec<Option<usize>> {
			let mut layout = Self::default();

			page.lines().map(|line| layout.columns(line)).collect()
		}

		/// The column a line ends at when roff prints it as written, nothing for a request and for a line roff wraps
		fn columns(&mut self, line: &str) -> Option<usize> {
			let Some(request) = line.strip_prefix('.') else {
				let hang = if self.tag { None } else { self.hang };
				self.tag = false;
				if !self.as_written {
					return None;
				}
				let margin = self.indents.iter().fold(MAN_MARGIN, |margin, indent| {
					margin + indent.expect("a `.RS` without a width stands over a line roff prints as written")
				});
				let hang =
					hang.map_or(0, |width| width.expect("a `.TP` without a width stands over a line roff prints as written"));

				return Some(self.moved.unwrap_or(margin + hang) + Self::width(line));
			};
			if request.starts_with("\\\"") {
				return None;
			}
			let mut words = request.split_whitespace();
			let name = words.next().unwrap_or_default();
			// a width is a plain number of columns, a sign or a unit is a form this test has not been told about
			let mut argument = || {
				let width = words.next()?;
				assert!(width.bytes().all(|byte| byte.is_ascii_digit()), "tell this test what the width in {line:?} means");

				width.parse::<usize>().ok()
			};

			match name {
				"nf" => self.as_written = true,
				"fi" => self.as_written = false,
				"in" => self.moved = argument(),
				"TP" => {
					self.hang = Some(argument());
					self.tag = true;
				}
				"PP" => self.hang = None,
				"RS" => {
					self.indents.push(argument());
					self.hang = None;
				}
				"RE" => {
					self.indents.pop();
					self.hang = None;
				}
				"SH" => {
					self.indents.clear();
					self.hang = None;
				}
				"TH" | "br" => {}
				_ => panic!("the man page uses `.{name}`, tell this test what that request does to a line"),
			}

			None
		}

		/// The columns a line takes once roff has read its escapes
		fn width(line: &str) -> usize {
			let mut columns = 0;
			let mut characters = line.chars();

			while let Some(character) = characters.next() {
				if character != '\\' {
					// a character of ASCII and a block of the banner take one column, a tab or a wide character would not
					let narrow =
						character == ' ' || character.is_ascii_graphic() || ('\u{2500}'..='\u{259F}').contains(&character);
					assert!(narrow, "the man page holds {character:?} in {line:?}, tell this test how many columns it takes");
					columns += 1;
					continue;
				}
				match characters.next() {
					// a font takes no room, `\fB` or by a name of two letters `\f(BI`
					Some('f') => {
						if characters.next() == Some('(') {
							characters.nth(1);
						}
					}
					// neither does `\&`
					Some('&') => {}
					// a character by its name prints one character, `\(aq`, and so do `\-` and `\e`
					Some('(') => {
						characters.nth(1);
						columns += 1;
					}
					Some('-' | 'e') => columns += 1,
					Some(escape) => panic!("{line:?} holds the escape `\\{escape}`, tell this test how wide it prints"),
					None => panic!("{line:?} ends on a backslash, tell this test what roff makes of that"),
				}
			}

			columns
		}
	}

	// HELP_STYLED, HELP_PLAIN

	#[test]
	fn the_screens_differ_only_by_styling() {
		assert!(!HELP_PLAIN.contains('\x1B'));
		assert_eq!(strip_styling(HELP_STYLED), HELP_PLAIN);
	}

	#[test]
	fn an_input_is_painted_green_on_black_and_ends_only_its_own_colors() {
		// the macro spells the codes out, they are the terminal target's own codes for these two colors
		let open = format!(
			"{}{}",
			Value::Green.ansi16_sgr().expect("green carries a fixed code"),
			Value::Black.ansi16_background_sgr().expect("black carries a fixed code")
		);

		assert!(
			HELP_STYLED.contains(&format!("Use {open}--next{ANSI_RESET}{ANSI_BACKGROUND_RESET} to start another text block"))
		);
	}

	#[test]
	fn the_help_prompts_with_the_sign_of_the_errors_and_the_demo() {
		// the sign and its bold are the same, the indent in front of it is each one's own
		assert!(HELP_PLAIN.contains(&format!("\n    {} cfonts hello\n", PROMPT_PLAIN.trim_start())));
		assert!(HELP_STYLED.contains(&format!("\n    {} cfonts hello\n", PROMPT_COLORED.trim_start())));
	}

	// Args::parse, Display for Args

	#[test]
	fn every_spelling_names_its_option_and_an_option_prints_as_its_long_name() {
		assert_eq!(SPELLINGS.map(|(argument, ..)| argument), Args::ALL, "the table lists every option, in order");

		for (argument, long, shorts) in SPELLINGS {
			assert_eq!(argument.to_string(), long);
			for spelling in iter::once(long).chain(shorts.iter().copied()) {
				assert_eq!(Args::parse(spelling).map(|(parsed, _)| parsed), Some(argument), "{spelling}");
			}
		}
	}

	#[test]
	fn what_is_no_spelling_names_no_option() {
		for spelling in ["", "-a", "--align", "color", "x"] {
			assert_eq!(Args::parse(spelling), None, "{spelling:?}");
		}
	}

	#[test]
	fn an_option_takes_a_width_the_way_its_name_would() {
		assert_eq!(format!("{:>8}|{:<6}|", Args::Align, Args::Font), "   align|font  |");
	}

	#[test]
	fn an_option_takes_a_value_exactly_when_apply_demands_one() {
		for argument in Args::ALL {
			let mut state = ParseState::default();
			state.options.blocks.push(CliBlockOptions::new("HI"));

			let demands_value = matches!(argument.apply(None, &mut state), Err(ParseError::MissingValue(_)));
			let (_, takes_value) = Args::parse(&argument.to_string()).expect("an option's long name is one of its spellings");

			assert_eq!(takes_value, demands_value, "the docs and `apply` disagree on whether {argument:?} takes a value");
		}
	}

	// Args::help

	#[test]
	fn every_block_sits_in_its_screen_in_the_order_of_the_options() {
		for (colored, screen) in [(true, HELP_STYLED), (false, HELP_PLAIN)] {
			let mut end_of_last = 0;

			for argument in Args::ALL {
				let block = argument.help(colored);
				let start = screen.find(block).expect("a block is a part of its screen");

				assert!(start >= end_of_last, "{argument:?} is out of order");
				assert!(strip_styling(block).starts_with(&format!("    --{argument}")), "{argument:?} names its long flag");
				assert_eq!(&screen[start + block.len()..start + block.len() + 2], "\n\n");
				end_of_last = start + block.len();
			}
		}
	}

	#[test]
	fn the_two_blocks_of_an_option_differ_only_by_styling() {
		for argument in Args::ALL {
			assert_eq!(strip_styling(argument.help(true)), argument.help(false), "{argument:?}");
		}
	}

	#[test]
	fn the_background_help_lists_every_color_but_candy() {
		let (_, values) =
			Args::Background.help(false).split_once("Possible arguments:").expect("backgrounds list their colors");

		for name in Color::<Text>::NAMES {
			assert_eq!(values.contains(name), name != "candy", "{name}");
		}
	}

	// MAN

	#[test]
	fn the_man_page_leaves_a_slot_for_the_version_and_one_for_the_date() {
		assert!(MAN.contains(VERSION_SLOT), "the roff writer spells the version as {VERSION_SLOT}");
		assert_eq!(MAN.matches(DATE_SLOT).count(), 1, "the roff writer spells the date once, as {DATE_SLOT}");
	}

	#[test]
	fn no_line_roff_prints_as_written_runs_past_the_width_of_the_man_page() {
		for (index, (line, columns)) in MAN.lines().zip(Layout::page(MAN)).enumerate() {
			let number = index + 1;

			if let Some(columns) = columns {
				assert!(
					columns <= MAN_WIDTH,
					"line {number} of the man page ends at column {columns}, the page holds {MAN_WIDTH}: {line:?}"
				);
			}
		}
	}

	// Layout

	#[test]
	fn the_layout_measures_a_line_only_between_nf_and_fi() {
		let page = ".\\\" a comment\n.TH PAGE 1\n.SH NAME\nwrapped\n.br\n.nf\nas written\n.fi\nwrapped again";

		assert_eq!(Layout::page(page), [None, None, None, None, None, None, Some(MAN_MARGIN + 10), None, None]);
	}

	#[test]
	fn the_layout_adds_the_width_of_every_open_rs_to_the_margin() {
		let page = ".SH NAME\n.nf\na\n.RS 4\nb\n.RS 2\nc\n.PP\nd\n.RE\ne";
		let columns: Vec<usize> = Layout::page(page).into_iter().flatten().collect();

		// one column for the letter, behind the margin and every block that is open, a paragraph closes none
		assert_eq!(
			columns,
			[MAN_MARGIN + 1, MAN_MARGIN + 4 + 1, MAN_MARGIN + 4 + 2 + 1, MAN_MARGIN + 4 + 2 + 1, MAN_MARGIN + 4 + 1]
		);
	}

	#[test]
	fn the_layout_closes_every_block_at_a_section() {
		let page = ".SH NAME\n.nf\n.RS 4\n.RS 2\n.SH NEXT\na";
		let columns: Vec<usize> = Layout::page(page).into_iter().flatten().collect();

		assert_eq!(columns, [MAN_MARGIN + 1]);
	}

	#[test]
	fn the_layout_sets_the_lines_behind_a_tag_the_width_of_their_tp_further_in() {
		let page = ".SH NAME\n.nf\n.TP 4\nt\nb\nc";
		let columns: Vec<usize> = Layout::page(page).into_iter().flatten().collect();

		// the tag itself sits at the margin
		assert_eq!(columns, [MAN_MARGIN + 1, MAN_MARGIN + 4 + 1, MAN_MARGIN + 4 + 1]);
		// a tag roff wraps is the tag all the same, the first line as written sits behind it
		assert_eq!(
			Layout::page(".SH NAME\n.TP 4\nwrapped tag\n.nf\nb"),
			[None, None, None, None, Some(MAN_MARGIN + 4 + 1)]
		);
	}

	#[test]
	fn the_layout_ends_a_tp_at_a_paragraph_a_block_and_the_end_of_one() {
		let page = ".SH NAME\n.nf\n.TP 4\nt\n.PP\np\n.TP 4\nt\n.RS 4\nr\n.TP 4\nu\nv\n.RE\na";
		let columns: Vec<usize> = Layout::page(page).into_iter().flatten().collect();

		// what follows a tag sits at the margin again: `p` behind the paragraph, `r` in a block that counts
		// from the margin, and `a` behind the block that held the last `.TP`
		assert_eq!(
			columns,
			[
				MAN_MARGIN + 1,
				MAN_MARGIN + 1,
				MAN_MARGIN + 1,
				MAN_MARGIN + 4 + 1,
				MAN_MARGIN + 4 + 1,
				MAN_MARGIN + 4 + 4 + 1,
				MAN_MARGIN + 1,
			]
		);
	}

	#[test]
	fn the_layout_moves_a_line_to_the_column_an_in_names_until_a_bare_in() {
		let page = ".SH NAME\n.nf\n.in 0\n  x\n.in\ny";
		let columns: Vec<usize> = Layout::page(page).into_iter().flatten().collect();

		assert_eq!(columns, [3, MAN_MARGIN + 1]);
	}

	#[test]
	fn the_layout_counts_what_a_line_prints_and_not_its_escapes() {
		for (line, columns) in [
			("plain", 5),
			("\\fBbold\\fR and \\f(BIboth\\fR", 13),
			("\\-\\-flag \\e", 8),
			("\\(aqit\\(aq \\(ga \\(ha \\(ti", 10),
			("\\&.hidden", 7),
			("  ██╗", 5),
		] {
			assert_eq!(Layout::width(line), columns, "{line}");
		}
	}

	#[test]
	fn the_layout_stops_at_what_it_was_not_taught() {
		for (page, sentence) in [
			(".sp\ntext", "the man page uses `.sp`"),
			(".nf\nsized \\s+2text", "holds the escape `\\s`"),
			(".nf\nends on \\", "ends on a backslash"),
			(".nf\na\tb", "the man page holds '\\t'"),
			(".in +2", "the width in \".in +2\""),
			(".nf\n.RS\nline", "a `.RS` without a width"),
			(".nf\n.TP\ntag\nline", "a `.TP` without a width"),
		] {
			// what the layout said as it stopped, nothing where the page ran through
			let stopped = panic::catch_unwind(|| Layout::page(page)).err();
			let said = stopped.as_ref().and_then(|stopped| {
				stopped.downcast_ref::<String>().map(String::as_str).or(stopped.downcast_ref::<&str>().copied())
			});

			assert!(said.is_some_and(|said| said.contains(sentence)), "{page:?} stopped with {said:?}");
		}
	}

	#[test]
	fn the_layout_lets_a_block_and_a_tag_without_a_width_stand_over_lines_roff_wraps() {
		assert_eq!(Layout::page(".RS\nwrapped\n.RE\n.TP\ntag\nwrapped"), [None; 6]);
	}

	#[test]
	fn the_committed_man_page_is_the_one_the_docs_compile_to() {
		let committed = fs::read_to_string(MAN_PATH).expect("crates/cfonts/cfonts.1 is committed, `make man` writes it");
		let expected = MAN.replace(VERSION_SLOT, VERSION);
		let mut found = committed.lines();

		for (index, line) in expected.lines().enumerate() {
			let number = index + 1;
			let Some(found) = found.next() else {
				panic!("cfonts.1 ends before line {number}, run `make man`");
			};

			match line.split_once(DATE_SLOT) {
				// the page keeps the day it was written, so any date fits the slot
				Some((before, after)) => assert!(
					found.len() >= before.len() + after.len() && found.starts_with(before) && found.ends_with(after),
					"line {number} of cfonts.1 is {found:?}, the docs compile to {line:?}, run `make man`"
				),
				None => assert_eq!(found, line, "line {number} of cfonts.1 drifted from the docs, run `make man`"),
			}
		}

		assert_eq!(found.next(), None, "cfonts.1 runs on after the page the docs compile to, run `make man`");
	}

	// This is the function that writes the man page via `make` in the event the man page has drifted and the above test fails
	#[test]
	#[ignore = "writes crates/cfonts/cfonts.1, `make man` runs it"]
	fn write_the_man_page() {
		let date = env::var(DATE_VARIABLE).expect("`make man` hands the date over in CFONTS_MAN_DATE");
		let page = MAN.replace(VERSION_SLOT, VERSION).replace(DATE_SLOT, &date);

		fs::write(MAN_PATH, page).expect("crates/cfonts/cfonts.1 can be written");
	}
}
