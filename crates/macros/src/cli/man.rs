//! The man page, written as roff from the words `source` read
//!
//! The resulting `cfonts.1` file is committed and tested,
//! if a drift is detected by the test the CI pipeline fails
//! to fix it you need to run `make man` to write a new man page which will use the same generator
//!
//! The macro cannot know three things so they are left in it as tags via the const str `VERSION` and `DATE` and later replaced:
//! - [`Man::VERSION`] - the version of the crate
//! - [`Man::DATE`]    - the day the page was written
//! - The values that are allowed for each command
//!
//! What the writer has to work with, all of it in `source`:
//! - [`Docs`] holds the sections in the order the help prints them
//! - `Text` is a list of `Part`s, words and the opening and closing of a `Mark`, so a marker maps onto a font escape
//! - `Text::plain` is the text without any marker
//! - `Values` tells a list of names from one free line
//!
//! On ROFF:
//!
//! https://www.troff.org/54.pdf
//!
//! A manual page is plain text that roff reads line by line
//! A line that starts with a dot is a command, every other line is text
//! An uppercase command is a macro of the `man` package, a bundle of steps with side effects
//! A lowercase command is a request built into roff, which does one thing
//! Text lines flow together into one paragraph unless a request says otherwise
//!
//! | Command                               | Stands for            | What it does                                    |
//! | ------------------------------------- | --------------------- | ----------------------------------------------- |
//! | `.TH name section date source manual` | Title Heading         | Macro: the title line,                          |
//! |                                       |                       | the first line of every page                    |
//! | `.SH title`                           | Section Heading       | Macro: a section heading,                       |
//! |                                       |                       | the text below it sits on the standard indent   |
//! | `.PP`                                 | Paragraph             | Macro: a new paragraph                          |
//! | `.TP <width>`                         | Tagged Paragraph      | Macro: a tagged entry, the next line is its tag |
//! |                                       |                       | and the lines after it its indented body,       |
//! |                                       |                       | the width sets how wide the tag column is       |
//! | `.RS <width>`                         | Relative indent Start | Macro: steps the left margin in,                |
//! |                                       |                       | by the indent in effect or by the width given   |
//! | `.RE <level>`                         | Relative indent End   | Macro: steps the left margin back out,          |
//! |                                       |                       | by one `.RS` or to the nesting level given      |
//! | `.br`                                 | break                 | Request: breaks the line,                       |
//! |                                       |                       | without it two lines of text flow into one      |
//! | `.fi`                                 | fill                  | Request: switches on word-wrap                  |
//! | `.nf`                                 | no fill               | Request: switches off word-wrap                 |
//!
//! Inside text a backslash starts an escape
//!
//! | Escape  | Stands for           | What it does                                                                |
//! | ------- | -------------------- | --------------------------------------------------------------------------- |
//! | `\fR`   | font Roman           | roman                                                                       |
//! | `\fB`   | font Bold            | bold                                                                        |
//! | `\fI`   | font Italic          | italic (underlined in some terminals)                                       |
//! | `\f(BI` | font Bold Italic     | bold and italic at once, fonts do not nest so the pair is a font of its own |
//! | `\fP`   | font Previous        | back to previous font                                                       |
//! | `\-`    | minus                | a minus sign, a bare `-` is a hyphen that may print as a typographic one    |
//! |         |                      | and no longer copies as a flag                                              |
//! | `\e`    | escape character     | a backslash, a bare `\` always starts an escape, word-wrap on or off,       |
//! |         |                      | so text never holds one                                                     |
//! | `\(aq`  | apostrophe quote     | a plain `'`, a line starting with ' reads as a request otherwise            |
//! | `\(ga`  | grave accent         | `` ` ``                                                                     |
//! | `\(ha`  | hat                  | `^`                                                                         |
//! | `\(ti`  | tilde                | `~`                                                                         |
//! | `\&`    | zero-width character | in front of a leading dot it keeps a text line from being read as a request |
//! | `.\"`   | comment              | comments, ignored by roff                                                   |
//!
//! Indentation
//!
//! - `.TP <width>` and `.RS <width>` share one width, 7 columns at the start of a section
//! - a width given to `.TP` sticks for every bare `.TP` and `.RS` after it, until a `.PP` or `.SH` resets it to 7
//! - `.RE [level]` steps back one `.RS`, with a level it jumps there, 1 is the margin of the section
//!
//! caveats:
//! - `.RE` steps back to the margin of the section and not to the body of a `.TP`
//! - `.RS 4` inside a `.TP` body counts its columns from that same margin
//! - arguments are split by spaces so double-quote an argument that include spaces, mostly in `.TH` positional arguments
//!
//! So the body of an entry holds its first line only, and everything after it sits in one `.RS` block,
//! which lands on the body column and gives every deeper block a margin to count from
//!
//! Lint the resulting manpage via:
//! - `mandoc -T lint crates/cfonts/cfonts.1`
//! - `groff -Kutf8 -Tutf8 -man -ww -z crates/cfonts/cfonts.1`

use std::fmt;

use crate::cli::source::{Docs, Mark, Part, Text, Values};

/// The name of that section, printed in the middle of the page header
const MANUAL: &str = "User Commands";

/// What a command starts with in examples
const PROMPT: &str = r#"\fB$\fR "#;
/// What the start of the line is if the example command is too long and wraps into the next line
const PROMPT_CONTINUATION: &str = "  ";
/// Each example starts with the comment
const EXAMPLE_COMMENT: &str = "# ";

/// ROFF commands alias
const TITLE_HEADING: &str = ".TH";
const SECTION_HEADING: &str = ".SH";
const PARAGRAPH: &str = ".PP\n";
const TAGGED_PARAGRAPH: &str = ".TP 4\n";
const TAGGED_PARAGRAPH_FLAT: &str = ".TP 0\n";
const INDENT_START: &str = ".RS 4\n";
const INDENT_END: &str = ".RE\n";
const BREAK: &str = ".br";
const FILL: &str = ".fi\n";
const NO_FILL: &str = ".nf\n";

/// ROFF formatting alias
const FMT_DEFAULT: &str = r#"\fR"#;
const FMT_BOLD: &str = r#"\fB"#;
const FMT_ITALIC: &str = r#"\fI"#;
const FMT_BOLD_ITALIC: &str = r#"\f(BI"#;

/// The four styles of a man page
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
	Roman,
	Bold,
	Italic,
	BoldItalic,
}

impl Style {
	/// The font for the marks that are open
	fn new(bold: u8, italic: u8) -> Self {
		match (bold > 0, italic > 0) {
			(false, false) => Self::Roman,
			(true, false) => Self::Bold,
			(false, true) => Self::Italic,
			(true, true) => Self::BoldItalic,
		}
	}
}

/// A font prints as the escape that switches to it
impl fmt::Display for Style {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str(match self {
			Self::Roman => FMT_DEFAULT,
			Self::Bold => FMT_BOLD,
			Self::Italic => FMT_ITALIC,
			Self::BoldItalic => FMT_BOLD_ITALIC,
		})
	}
}

/// The man page of one set of docs
pub(crate) struct Man<'a> {
	docs: &'a Docs,
	page: String,
	bold: u8,
	italic: u8,
	style: Style,
	slots: Vec<usize>,
}

impl<'a> Man<'a> {
	/// The slot the version of the crate is written into
	pub(crate) const VERSION: &'static str = "{version}";

	/// The slot the day the page was written is put into
	pub(crate) const DATE: &'static str = "{date}";

	/// What is written in front of every name of a list of values, the code that turns bold on
	pub(crate) const NAME_OPEN: &'static str = FMT_BOLD;

	/// What is written behind every name of a list of values, the code that turns back to roman
	pub(crate) const NAME_CLOSE: &'static str = FMT_DEFAULT;

	/// What is written between two names of a list of values
	pub(crate) const NAMES_COMMA: &'static str = ", ";

	/// Generate the man page contents
	///
	/// This function is used in both the drift test as well as the writer `make man`
	pub(crate) fn generate(docs: &'a Docs) -> Result<(String, Vec<usize>), String> {
		let mut man = Self { docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };

		man.warning();
		man.title();
		man.banner();
		man.name();
		man.synopsis();
		man.description();
		man.options();
		man.environment();
		man.examples();

		Ok((man.page, man.slots))
	}

	/// Add a warning to the top of the file to not edit it manually
	fn warning(&mut self) {
		self.page.push_str(concat!(
			r#".\" ====================================="#,
			"\n",
			r#".\" GENERATED BY `make man`, DO NOT EDIT!"#,
			"\n",
			r#".\" ====================================="#,
			"\n",
		));
	}

	/// The title line: the name in capitals, the section, the date, the version and the manual the page belongs to
	fn title(&mut self) {
		let name = self.docs.name.plain();
		let title = format!(
			"{TITLE_HEADING} {} 1 \"{}\" \"{name} {}\" \"{MANUAL}\"\n",
			name.to_uppercase(),
			Self::DATE,
			Self::VERSION
		);

		self.page.push_str(&title);
	}

	/// Add the cfonts banner
	///
	/// This may fail to render on non-utf-8 terminals but then in those terminals cfonts wouldn't really run
	fn banner(&mut self) {
		self.page.push_str(NO_FILL);
		self.page.push_str(concat!(
			".in 0\n",
			"      ██████╗ ███████╗  ██████╗  ███╗   ██╗ ████████╗ ███████╗\n",
			"     ██╔════╝ ██╔════╝ ██╔═══██╗ ████╗  ██║ ╚══██╔══╝ ██╔════╝\n",
			"     ██║      █████╗   ██║   ██║ ██╔██╗ ██║    ██║    ███████╗\n",
			"     ██║      ██╔══╝   ██║   ██║ ██║╚██╗██║    ██║    ╚════██║\n",
			"     ╚██████╗ ██║      ╚██████╔╝ ██║ ╚████║    ██║    ███████║\n",
			"      ╚═════╝ ╚═╝       ╚═════╝  ╚═╝  ╚═══╝    ╚═╝    ╚══════╝\n",
			".in\n",
		));
		self.page.push_str(FILL);
	}

	/// The name section, the one line `whatis` and `man -k` index
	fn name(&mut self) {
		let name = format!("{SECTION_HEADING} NAME\n{} \\- {}\n", self.docs.name.plain(), self.docs.tagline.plain());

		self.page.push_str(&name);
	}

	/// Insert parsed text into our page
	fn parse_insert(&mut self, input: &Text) {
		for part in &input.parts {
			match part {
				Part::Open(Mark::Strong | Mark::Code) => self.bold += 1,
				Part::Close(Mark::Strong | Mark::Code) => self.bold -= 1,
				Part::Open(Mark::Emphasis) => self.italic += 1,
				Part::Close(Mark::Emphasis) => self.italic -= 1,
				Part::Words(words) => {
					self.font();
					self.escape_insert(words);
				}
			}
		}
		self.font();
	}

	/// The font for what is open right now
	fn font(&mut self) {
		let font = Style::new(self.bold, self.italic);

		if font != self.style {
			self.page.push_str(&font.to_string());
			self.style = font;
		}
	}

	/// Insert parsed text one escaped character into our page
	fn escape_insert(&mut self, input: &str) {
		for c in input.chars() {
			match c {
				'\\' => self.page.push_str("\\e"),
				'-' => self.page.push_str("\\-"),
				'\'' => self.page.push_str("\\(aq"),
				'`' => self.page.push_str("\\(ga"),
				'^' => self.page.push_str("\\(ha"),
				'~' => self.page.push_str("\\(ti"),
				'.' if self.page.is_empty() || self.page.ends_with('\n') => self.page.push_str("\\&."),
				_ => self.page.push(c),
			}
		}
	}

	// Adding synopsis
	fn synopsis(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} SYNOPSIS\n{NO_FILL}"));
		for text in &self.docs.synopsis {
			self.parse_insert(text);
			self.page.push('\n');
		}
		self.page.push_str(FILL);
	}

	// Adding description
	fn description(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} DESCRIPTION\n"));
		let mut line = self.docs.description.iter().peekable();
		while let Some(text) = line.next() {
			self.parse_insert(text);
			self.page.push('\n');
			if line.peek().is_some() {
				self.page.push_str(&format!("{BREAK}\n"));
			}
		}
	}

	// Adding options
	fn options(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} OPTIONS\n"));
		for option in &self.docs.options {
			// long flags
			self.page.push_str(&format!("{TAGGED_PARAGRAPH}{FMT_BOLD}"));
			self.escape_insert("--");
			self.escape_insert(&option.long);

			// short flags
			for short in &option.shorts {
				self.page.push_str(&format!("{FMT_DEFAULT}, {FMT_BOLD}"));
				self.escape_insert("-");
				self.page.push_str(short);
			}

			// title
			self.page.push_str(&format!("{FMT_DEFAULT}\n"));
			self.parse_insert(&option.title);
			self.page.push_str(&format!("\n{INDENT_START}"));

			// scope
			if !option.scope.is_empty() {
				self.italic += 1;
				let mut scope_iter = option.scope.iter().peekable();
				while let Some(scope) = scope_iter.next() {
					self.parse_insert(scope);
					if scope_iter.peek().is_some() {
						self.page.push_str(&format!("\n{BREAK}\n"));
					} else {
						self.italic -= 1;
						self.font();
						self.page.push('\n');
					}
				}
			}

			// description
			if !option.description.is_empty() {
				if !option.scope.is_empty() {
					self.page.push_str(&format!("{BREAK}\n"));
				}
				let mut description_iter = option.description.iter().peekable();
				while let Some(description) = description_iter.next() {
					self.parse_insert(description);
					if description_iter.peek().is_some() {
						self.page.push_str(&format!("\n{BREAK}\n"));
					} else {
						self.page.push('\n');
					}
				}
			}

			// allowed values
			match &option.values {
				Values::Names(_, _) => {
					self.page.push_str(&format!("{PARAGRAPH}Possible arguments:\n{INDENT_START}"));
					self.slots.push(self.page.len());
					self.page.push_str(&format!("\n{INDENT_END}"));
				}
				Values::Free(values) => {
					self.page.push_str(&format!("{PARAGRAPH}Possible arguments:\n{INDENT_START}"));
					self.parse_insert(values);
					self.page.push_str(&format!("\n{INDENT_END}"));
				}
				Values::None => {}
			}

			// examples
			if !option.examples.is_empty() {
				self.page.push_str(&format!(
					"{PARAGRAPH}Example{}:\n{INDENT_START}{NO_FILL}",
					if option.examples.len() > 1 { "s" } else { "" }
				));

				for example in &option.examples {
					self.page.push_str(PROMPT);
					self.parse_insert(example);
					self.page.push('\n');
				}
				self.page.push_str(&format!("{FILL}{INDENT_END}"));
			}

			self.page.push_str(INDENT_END);
		}
	}

	// Adding environment
	fn environment(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} ENVIRONMENT\n"));
		for env in &self.docs.environment {
			self.page.push_str(&format!("{TAGGED_PARAGRAPH}{FMT_BOLD}"));
			self.parse_insert(&env.name);
			self.page.push_str(&format!("{FMT_DEFAULT}\n{NO_FILL}"));
			let mut is_first_line = true;
			for line in &env.lines {
				if !is_first_line {
					self.page.push('\n');
				}
				is_first_line = false;
				if line.deeper {
					self.page.push_str("    ");
				}
				self.parse_insert(&line.text);
			}
			self.page.push_str(&format!("\n{FILL}"));
		}
	}

	// Adding examples
	fn examples(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} EXAMPLES\n"));
		for example in &self.docs.examples {
			self.page.push_str(&format!("{TAGGED_PARAGRAPH_FLAT}{EXAMPLE_COMMENT}"));
			self.parse_insert(&example.comment);
			self.page.push_str(&format!("\n{NO_FILL}"));
			for command in &example.commands {
				let mut lines = command.iter().peekable();
				self.page.push_str(PROMPT);
				while let Some(line) = lines.next() {
					self.parse_insert(line);
					if lines.peek().is_some() {
						self.page.push_str(&format!("\n{PROMPT_CONTINUATION}"));
					}
				}
				self.page.push('\n');
			}
			self.page.push_str(FILL);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::cli::source::{Line, Marks};

	#[test]
	fn the_page_opens_with_the_title_line_and_its_two_slots() {
		let (page, _) = Man::generate(&Docs::fixture()).expect("the fixture writes as roff");

		assert!(page.contains(&format!(".TH CFONTS 1 \"{{date}}\" \"cfonts {{version}}\" \"{MANUAL}\"\n")), "{page}");
	}

	#[test]
	fn warning_says_not_to_edit() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.warning();

		assert!(man.page.contains("DO NOT EDIT!"));
	}

	#[test]
	fn title_contains_version_date_placeholders() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.title();

		assert!(man.page.contains("{date}"));
		assert!(man.page.contains("{version}"));
	}

	#[test]
	fn banner_contains_art() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.banner();

		assert!(man.page.contains("█║"));
	}

	#[test]
	fn name_contains_name() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.name();

		assert!(man.page.contains("cfonts"));
	}

	#[test]
	fn parse_insert_renders_markdown() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.parse_insert(&Text {
			parts: vec![
				Part::Words(String::from("roman")),
				Part::Open(Mark::Strong),
				Part::Words(String::from("bold")),
				Part::Close(Mark::Strong),
				Part::Words(String::from("roman")),
				Part::Open(Mark::Emphasis),
				Part::Words(String::from("italic")),
				Part::Open(Mark::Strong),
				Part::Words(String::from("bolditalic")),
				Part::Close(Mark::Strong),
				Part::Close(Mark::Emphasis),
				Part::Words(String::from("roman")),
			],
			place: 0,
		});

		assert_eq!(man.page, String::from("roman\\fBbold\\fRroman\\fIitalic\\f(BIbolditalic\\fRroman"));
	}

	#[test]
	fn font_is_written_only_when_it_changes() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };

		man.font();
		assert_eq!(man.page, "");

		man.bold = 1;
		man.font();
		man.bold = 2;
		man.font();
		man.font();
		assert_eq!(man.page, "\\fB");

		man.italic = 1;
		man.font();
		assert_eq!(man.page, "\\fB\\f(BI");

		man.bold = 0;
		man.font();
		assert_eq!(man.page, "\\fB\\f(BI\\fI");

		man.italic = 0;
		man.font();
		assert_eq!(man.page, "\\fB\\f(BI\\fI\\fR");
		assert_eq!(man.style, Style::Roman);
	}

	#[test]
	fn all_content_is_escaped() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.escape_insert(r#".c\f-o'n`t^s~y.ay"#);

		assert_eq!(man.page, String::from(r#"\&.c\ef\-o\(aqn\(gat\(has\(tiy.ay"#));
	}

	#[test]
	fn synopsis_lists_every_form_and_ends_each_line_in_roman() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.synopsis();

		assert_eq!(
			man.page,
			".SH SYNOPSIS\n.nf\n\\fBcfonts\\fR <\\fItext\\fR> [\\fIoptions\\fR]\n\\fBcfonts\\fR \\fB\\-\\-help\\fR\n.fi\n"
		);
	}

	#[test]
	fn description_breaks_between_its_lines_and_not_after_the_last() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.description();

		assert_eq!(man.page, ".SH DESCRIPTION\nRender text\n.br\nUse \\fB\\-\\-next\\fR for another block\n");
	}

	#[test]
	fn options_list_a_switch_from_its_flags_to_its_one_example() {
		let mut docs = Docs::fixture();
		docs.options.remove(0);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert_eq!(
			man.page,
			concat!(
				".SH OPTIONS\n",
				".TP 4\n",
				"\\fB\\-\\-version\\fR, \\fB\\-v\\fR, \\fB\\-V\\fR\n",
				"Print the version and exit\n",
				".RS 4\n",
				".PP\n",
				"Example:\n",
				".RS 4\n",
				".nf\n",
				"\\fB$\\fR cfonts \\-\\-version\n",
				".fi\n",
				".RE\n",
				".RE\n",
			)
		);
	}

	#[test]
	fn options_write_one_block_per_option_in_the_order_of_the_docs() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		let blocks: Vec<&str> = man.page.split(".TP 4\n").collect();

		assert_eq!(blocks.len(), 3, "{}", man.page);
		assert_eq!(blocks[0], ".SH OPTIONS\n");
		assert!(blocks[1].starts_with("\\fB\\-\\-align\\fR, \\fB\\-a\\fR\n"), "{}", blocks[1]);
		assert!(blocks[2].starts_with("\\fB\\-\\-version\\fR, \\fB\\-v\\fR, \\fB\\-V\\fR\n"), "{}", blocks[2]);
		for block in &blocks[1..] {
			assert!(block.ends_with(".RE\n"), "{block}");
		}
	}

	#[test]
	fn options_escape_the_hyphens_of_a_long_flag() {
		let mut docs = Docs::fixture();
		docs.options[0].long = String::from("max-length");
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains(".TP 4\n\\fB\\-\\-max\\-length\\fR, \\fB\\-a\\fR\n"), "{}", man.page);
	}

	#[test]
	fn options_write_a_long_flag_alone_where_no_short_one_stands() {
		let mut docs = Docs::fixture();
		docs.options[0].shorts.clear();
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains(".TP 4\n\\fB\\-\\-align\\fR\nAlign the output\n"), "{}", man.page);
	}

	#[test]
	fn options_break_between_the_lines_of_a_scope_and_of_a_description() {
		let all = |source: &str| Text::read(source, Marks::All, 0).expect("the markers close");
		let mut docs = Docs::fixture();
		docs.options[0].scope = vec![all("Applies to the first block"), all("and to no other")];
		docs.options[0].description = vec![all("One line"), all("and `another`")];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains("\\fIApplies to the first block\n.br\nand to no other"), "{}", man.page);
		assert!(man.page.contains(".br\nOne line\n.br\nand \\fBanother\\fR\n.PP\n"), "{}", man.page);
	}

	#[test]
	fn options_end_a_description_before_the_examples_of_a_switch() {
		let mut docs = Docs::fixture();
		docs.options[0].values = Values::None;
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains("\\fB0\\fR is no alignment\n.PP\nExamples:\n"), "{}", man.page);
	}

	#[test]
	fn options_open_the_values_right_under_the_title_where_nothing_else_stands() {
		let mut docs = Docs::fixture();
		docs.options[1].values = Values::Names(1, 0);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains("Print the version and exit\n.RS 4\n.PP\nPossible arguments:\n"), "{}", man.page);
	}

	#[test]
	fn options_write_a_line_of_sample_values_with_its_marks() {
		let mut docs = Docs::fixture();
		docs.options[0].values =
			Values::Free(Text::read("`0`, `10`, `20`...", Marks::All, 0).expect("the backticks close"));
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(
			man.page.contains(concat!(
				"is no alignment\n",
				".PP\n",
				"Possible arguments:\n",
				".RS 4\n",
				"\\fB0\\fR, \\fB10\\fR, \\fB20\\fR...\n",
				".RE\n",
				".PP\n",
			)),
			"{}",
			man.page
		);
	}

	#[test]
	fn options_leave_a_slot_where_the_names_of_a_list_go() {
		let mut docs = Docs::fixture();
		docs.options[1].values = Values::Names(1, 0);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		// one slot for every list, in the order of the options, each inside the block of its option
		let second = man.page.rfind(".TP 4\n").expect("the fixture holds two options");

		assert_eq!(man.slots.len(), 2);
		assert!(man.slots[0] < second && second < man.slots[1], "{:?} around {second}", man.slots);
		for slot in &man.slots {
			assert!(man.page[..*slot].ends_with(".PP\nPossible arguments:\n.RS 4\n"), "{}", &man.page[..*slot]);
			assert!(man.page[*slot..].starts_with("\n.RE\n"), "{}", &man.page[*slot..]);
		}
	}

	#[test]
	fn options_leave_no_slot_where_no_list_of_names_stands() {
		let mut docs = Docs::fixture();
		docs.options[0].values =
			Values::Free(Text::read("`0`, `10`, `20`...", Marks::All, 0).expect("the backticks close"));
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.slots.is_empty(), "{:?}", man.slots);
	}

	#[test]
	fn options_write_a_command_as_typed_behind_the_prompt() {
		let mut docs = Docs::fixture();
		docs.options[0].examples =
			vec![Text::read(r"echo `date` | cfonts --align left \", Marks::None, 0).expect("a command reads no marker")];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(
			man
				.page
				.contains(".PP\nExample:\n.RS 4\n.nf\n\\fB$\\fR echo \\(gadate\\(ga | cfonts \\-\\-align left \\e\n.fi\n.RE\n"),
			"{}",
			man.page
		);
	}

	#[test]
	fn options_list_an_option_from_its_flags_to_its_examples() {
		let mut docs = Docs::fixture();
		docs.options.truncate(1);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert_eq!(
			man.page,
			concat!(
				".SH OPTIONS\n",
				".TP 4\n",
				"\\fB\\-\\-align\\fR, \\fB\\-a\\fR\n",
				"Align the output\n",
				".RS 4\n",
				"\\fIThis will apply globally\\fR\n",
				".br\n",
				"\\fB0\\fR is no alignment\n",
				".PP\n",
				"Possible arguments:\n",
				".RS 4\n",
				"\n",
				".RE\n",
				".PP\n",
				"Examples:\n",
				".RS 4\n",
				".nf\n",
				"\\fB$\\fR cfonts hello \\-\\-align center\n",
				"\\fB$\\fR cfonts hi \\-\\-align right\n",
				".fi\n",
				".RE\n",
				".RE\n",
			)
		);
	}

	#[test]
	fn options_keep_a_scope_italic_behind_a_mark() {
		let mut docs = Docs::fixture();
		docs.options[0].scope =
			vec![Text::read("after `--next` it colors only that block", Marks::All, 0).expect("the backticks close")];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains(".RS 4\n\\fIafter \\f(BI\\-\\-next\\fI it colors only that block\\fR\n"), "{}", man.page);
	}

	#[test]
	fn options_end_the_italic_of_a_scope_where_no_description_follows() {
		let mut docs = Docs::fixture();
		docs.options[0].description.clear();
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains(".RS 4\n\\fIThis will apply globally\\fR\n.PP\nPossible arguments:\n"), "{}", man.page);
	}

	#[test]
	fn options_end_the_italic_of_a_scope_right_before_the_examples() {
		let mut docs = Docs::fixture();
		docs.options[0].description.clear();
		docs.options[0].values = Values::None;
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains(".RS 4\n\\fIThis will apply globally\\fR\n.PP\nExamples:\n"), "{}", man.page);
	}

	#[test]
	fn options_start_a_description_right_under_the_title_where_no_scope_stands() {
		let mut docs = Docs::fixture();
		docs.options[0].scope.clear();
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.contains("Align the output\n.RS 4\n\\fB0\\fR is no alignment\n.PP\n"), "{}", man.page);
	}

	#[test]
	fn options_close_a_block_behind_its_values_where_no_example_stands() {
		let mut docs = Docs::fixture();
		docs.options.truncate(1);
		docs.options[0].examples.clear();
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.options();

		assert!(man.page.ends_with(".PP\nPossible arguments:\n.RS 4\n\n.RE\n.RE\n"), "{}", man.page);
	}

	#[test]
	fn environment_lists_a_variable_from_its_name_to_its_last_line() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		assert_eq!(
			man.page,
			concat!(
				".SH ENVIRONMENT\n",
				".TP 4\n",
				"\\fBFORCE_COLOR\\fR\n",
				".nf\n",
				"Override \\fBNO_COLOR\\fR\n",
				"    \\fBTERM\\fR, \\fBCI\\fR\n",
				".fi\n",
			)
		);
	}

	#[test]
	fn environment_writes_one_entry_per_variable_in_the_order_of_the_docs() {
		let mut docs = Docs::fixture();
		let mut second = docs.environment[0].clone();
		second.name = Text::read("NO_COLOR", Marks::None, 0).expect("a name reads no marker");
		docs.environment.push(second);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		let entries: Vec<&str> = man.page.split(".TP 4\n").collect();

		assert_eq!(entries.len(), 3, "{}", man.page);
		assert_eq!(entries[0], ".SH ENVIRONMENT\n");
		assert!(entries[1].starts_with("\\fBFORCE_COLOR\\fR\n"), "{}", entries[1]);
		assert!(entries[2].starts_with("\\fBNO_COLOR\\fR\n"), "{}", entries[2]);
		for entry in &entries[1..] {
			assert!(entry.ends_with(".fi\n"), "{entry}");
		}
	}

	#[test]
	fn environment_escapes_the_hyphen_of_a_name() {
		let mut docs = Docs::fixture();
		docs.environment[0].name = Text::read("FORCE-COLOR", Marks::None, 0).expect("a name reads no marker");
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		assert!(man.page.contains(".TP 4\n\\fBFORCE\\-COLOR\\fR\n.nf\n"), "{}", man.page);
	}

	#[test]
	fn environment_sets_the_lines_of_a_nested_list_four_columns_in() {
		let all = |source: &str| Text::read(source, Marks::All, 0).expect("the markers close");
		let mut docs = Docs::fixture();
		docs.environment[0].lines = vec![
			Line { text: all("Terminal hints:"), deeper: false },
			Line { text: all("`TERM`, `TMUX`"), deeper: true },
			Line { text: all("`COLORTERM`"), deeper: true },
			Line { text: all("Back at the margin"), deeper: false },
		];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		assert!(
			man.page.contains(concat!(
				".nf\n",
				"Terminal hints:\n",
				"    \\fBTERM\\fR, \\fBTMUX\\fR\n",
				"    \\fBCOLORTERM\\fR\n",
				"Back at the margin\n",
				".fi\n",
			)),
			"{}",
			man.page
		);
	}

	#[test]
	fn environment_writes_a_line_with_its_marks() {
		let mut docs = Docs::fixture();
		docs.environment[0].lines[0].text =
			Text::read("`0` removes the limit, *max length* _still_ applies", Marks::All, 0).expect("the markers close");
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		assert!(
			man.page.contains(".nf\n\\fB0\\fR removes the limit, \\fBmax length\\fR \\fIstill\\fR applies\n"),
			"{}",
			man.page
		);
	}

	#[test]
	fn environment_guards_a_line_that_starts_with_a_dot() {
		let all = |source: &str| Text::read(source, Marks::All, 0).expect("the markers close");
		let mut docs = Docs::fixture();
		docs.environment[0].lines = vec![
			Line { text: all(".cfonts is read first"), deeper: false },
			Line { text: all(".config after it"), deeper: false },
		];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.environment();

		assert!(man.page.contains(".nf\n\\&.cfonts is read first\n\\&.config after it\n.fi\n"), "{}", man.page);
	}

	#[test]
	fn examples_list_a_group_from_its_comment_to_its_one_command() {
		let mut docs = Docs::fixture();
		docs.examples.truncate(1);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert_eq!(man.page, ".SH EXAMPLES\n.TP 0\n# the default font\n.nf\n\\fB$\\fR cfonts hello\n.fi\n");
	}

	#[test]
	fn examples_list_a_group_from_its_comment_to_its_last_command() {
		let mut docs = Docs::fixture();
		docs.examples.remove(0);
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert_eq!(
			man.page,
			concat!(
				".SH EXAMPLES\n",
				".TP 0\n",
				"# two blocks\n",
				".nf\n",
				"\\fB$\\fR cfonts a \\e\n",
				"  \\-\\-next b\n",
				"\\fB$\\fR cfonts \\-\\-demo\n",
				".fi\n",
			)
		);
	}

	#[test]
	fn examples_write_one_entry_per_group_in_the_order_of_the_docs() {
		let mut man =
			Man { docs: &Docs::fixture(), page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		let entries: Vec<&str> = man.page.split(".TP 0\n").collect();

		assert_eq!(entries.len(), 3, "{}", man.page);
		assert_eq!(entries[0], ".SH EXAMPLES\n");
		assert!(entries[1].starts_with("# the default font\n"), "{}", entries[1]);
		assert!(entries[2].starts_with("# two blocks\n"), "{}", entries[2]);
		for entry in &entries[1..] {
			assert!(entry.ends_with(".fi\n"), "{entry}");
		}
	}

	#[test]
	fn examples_write_a_comment_with_its_marks() {
		let mut docs = Docs::fixture();
		docs.examples[0].comment =
			Text::read("`tiny` is *one* font, _block_ another", Marks::All, 0).expect("the markers close");
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert!(
			man.page.contains(".TP 0\n# \\fBtiny\\fR is \\fBone\\fR font, \\fIblock\\fR another\n.nf\n"),
			"{}",
			man.page
		);
	}

	#[test]
	fn examples_write_a_command_as_typed_behind_the_prompt() {
		let mut docs = Docs::fixture();
		docs.examples[0].commands = vec![vec![
			Text::read(r"echo `date` | cfonts --align left \", Marks::None, 0).expect("a command reads no marker"),
		]];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert!(
			man.page.contains(".nf\n\\fB$\\fR echo \\(gadate\\(ga | cfonts \\-\\-align left \\e\n.fi\n"),
			"{}",
			man.page
		);
	}

	#[test]
	fn examples_set_the_continuation_lines_of_a_command_two_columns_in() {
		let none = |source: &str| Text::read(source, Marks::None, 0).expect("a command reads no marker");
		let mut docs = Docs::fixture();
		docs.examples[0].commands = vec![vec![none("cat notes.txt |"), none("sort |"), none("cfonts")]];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert!(man.page.contains(".nf\n\\fB$\\fR cat notes.txt |\n  sort |\n  cfonts\n.fi\n"), "{}", man.page);
	}

	#[test]
	fn examples_start_every_command_of_a_group_on_a_new_line() {
		let none = |source: &str| Text::read(source, Marks::None, 0).expect("a command reads no marker");
		let mut docs = Docs::fixture();
		docs.examples[0].commands = vec![vec![none("cfonts one")], vec![none("cfonts two")], vec![none("cfonts three")]];
		let mut man = Man { docs: &docs, page: String::new(), bold: 0, italic: 0, style: Style::Roman, slots: Vec::new() };
		man.examples();

		assert!(
			man.page.contains(".nf\n\\fB$\\fR cfonts one\n\\fB$\\fR cfonts two\n\\fB$\\fR cfonts three\n.fi\n"),
			"{}",
			man.page
		);
	}
}
