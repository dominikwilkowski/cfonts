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
//! Use `mandoc -T lint crates/cfonts/cfonts.1` to lint result

use std::fmt;

use crate::cli::source::{Docs, Mark, Part, Text, Values};

/// The name of that section, printed in the middle of the page header
const MANUAL: &str = "User Commands";

/// What a command starts with in examples
const _PROMPT: &str = "$ ";
/// What the start of the line is if the example command is too long and wraps into the next line
const _PROMPT_CONTINUATION: &str = "  ";

/// ROFF commands alias
const TITLE_HEADING: &str = ".TH";
const SECTION_HEADING: &str = ".SH";
const PARAGRAPH: &str = ".PP";
const TAGGED_PARAGRAPH: &str = ".TP";
const INDENT_START: &str = ".RS\n";
const INDENT_END: &str = ".RE\n";
const BREAK: &str = ".br";
const FILL: &str = ".fi";
const NO_FILL: &str = ".nf";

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
			"\n",
			".in 0\n",
			"     ██████╗ ███████╗  ██████╗  ███╗   ██╗ ████████╗ ███████╗\n",
			"    ██╔════╝ ██╔════╝ ██╔═══██╗ ████╗  ██║ ╚══██╔══╝ ██╔════╝\n",
			"    ██║      █████╗   ██║   ██║ ██╔██╗ ██║    ██║    ███████╗\n",
			"    ██║      ██╔══╝   ██║   ██║ ██║╚██╗██║    ██║    ╚════██║\n",
			"    ╚██████╗ ██║      ╚██████╔╝ ██║ ╚████║    ██║    ███████║\n",
			"     ╚═════╝ ╚═╝       ╚═════╝  ╚═╝  ╚═══╝    ╚═╝    ╚══════╝\n",
			".in\n",
		));
		self.page.push_str(FILL);
		self.page.push('\n');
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
		self.page.push_str(&format!("{SECTION_HEADING} SYNOPSIS\n{NO_FILL}\n"));
		for text in self.docs.synopsis.iter() {
			self.parse_insert(text);
			self.page.push('\n');
		}
		self.page.push_str(&format!("{FILL}\n"));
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
		for option in self.docs.options.iter() {
			// long flags
			self.page.push_str(&format!("{TAGGED_PARAGRAPH}\n{FMT_BOLD}"));
			self.escape_insert("--");
			self.escape_insert(&option.long);

			// short flags
			for short in option.shorts.iter() {
				self.page.push_str(&format!("{FMT_DEFAULT}, {FMT_BOLD}"));
				self.escape_insert("-");
				self.page.push_str(short);
			}

			// title
			self.page.push_str(&format!("{FMT_DEFAULT}\n"));
			self.parse_insert(&option.title);
			self.page.push('\n');
			self.page.push_str(INDENT_START);

			// scope
			if !option.scope.is_empty() {
				self.page.push_str(FMT_ITALIC);
				let mut scope_iter = option.scope.iter().peekable();
				while let Some(scope) = scope_iter.next() {
					self.parse_insert(scope);
					if scope_iter.peek().is_some() {
						self.page.push_str(&format!("\n{BREAK}\n"));
					}
				}
			}

			// description
			self.page.push_str(&format!("{FMT_DEFAULT}\n{BREAK}\n"));
			let mut description_iter = option.description.iter().peekable();
			while let Some(description) = description_iter.next() {
				self.parse_insert(description);
				if description_iter.peek().is_some() {
					self.page.push_str(&format!("\n{BREAK}\n"));
				}
			}

			// allowed values
			self.page.push('\n');
			match &option.values {
				Values::Names(_, _) => {
					self.page.push_str(&format!("{PARAGRAPH}\nPossible arguments:\n{INDENT_START}"));
					self.slots.push(self.page.len());
					self.page.push_str(&format!("\n{INDENT_END}"));
				}
				Values::Free(values) => {
					self.page.push_str(&format!("{PARAGRAPH}\nPossible arguments:\n{INDENT_START}"));
					self.parse_insert(values);
					self.page.push_str(&format!("\n{INDENT_END}"));
				}
				Values::None => {}
			}
			self.page.push_str(&format!("\n{INDENT_END}\n"));

			// examples
			// TODO
		}
	}

	// Adding environment
	fn environment(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} ENVIRONMENT\n"));
		// TODO
	}

	// Adding examples
	fn examples(&mut self) {
		self.page.push_str(&format!("{SECTION_HEADING} EXAMPLES\n"));
		// TODO
	}
}

#[cfg(test)]
mod tests {
	use super::*;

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
}
