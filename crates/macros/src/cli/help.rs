//! The help screen: the docs laid out for a terminal, styled or plain
//!
//! Section titles sit on the margin and their lines one indent in, the way the man page lays them out
//! What an option or a variable holds sits one indent deeper, values and the commands of an option one more
//! Every option is one block, and the screen remembers where each block sits so an error message can quote it
//!
//! The names of a list of values are not written here, the macro cannot read the const that holds them
//! A list leaves a slot in the screen, and cfonts writes its names in while it compiles, see `fill.rs`

use std::ops::Range;

use crate::cli::source::{DocOption, Docs, Mark, Part, Text, Values};

/// The columns of the terminal the help is written for
pub(crate) const SCREEN_WIDTH: usize = 80;

/// One level of indentation
const INDENT: &str = "    ";

/// The line break and indent a line of an option or a variable starts with, and the deeper one a value starts with
const LINE_LEAD: &str = "\n        ";
const VALUE_LEAD: &str = "\n            ";

/// What a command starts with, and what a continued line of it starts with to stand under its first word
const PROMPT: &str = "$";
const PROMPT_CONTINUATION: &str = "  ";

/// The section titles, in the order the screen prints them
const NAME: &str = "NAME";
const SYNOPSIS: &str = "SYNOPSIS";
const DESCRIPTION: &str = "DESCRIPTION";
const OPTIONS: &str = "OPTIONS";
const ENVIRONMENT: &str = "ENVIRONMENT";
const EXAMPLES: &str = "EXAMPLES";

/// The labels inside an option, over the values it takes and over its examples
const VALUES_LABEL: &str = "Possible arguments:";
const EXAMPLES_LABEL: &str = "Examples:";

/// What parts two names on a line of a value list
const NAMES_COMMA: &str = ", ";

/// Bold and underline, each with the code that ends it alone, and italic, which the reset below ends
const BOLD: &str = "\x1B[1m";
const BOLD_END: &str = "\x1B[22m";
const UNDERLINE: &str = "\x1B[4m";
const UNDERLINE_END: &str = "\x1B[24m";
const ITALIC: &str = "\x1B[3m";

/// The colors of an input, green on black, and the codes that end the two colors and nothing else,
/// so bold or italic text around an input keeps its emphasis
const INPUT: &str = "\x1B[32m\x1B[40m";
const INPUT_END: &str = "\x1B[39m\x1B[49m";

/// The code that ends every style at once
const RESET: &str = "\x1B[0m";

/// Where something written in the docs starts on the screen: the byte it starts at, and the place it was written at
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Origin {
	pub(crate) at: usize,
	pub(crate) place: usize,
}

/// One rendered help screen, where each option's block sits in it, in the order of the options,
/// and where every text and flag line starts, so a rule about a line can blame what wrote it
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Screen {
	pub(crate) text: String,
	pub(crate) blocks: Vec<Range<usize>>,
	pub(crate) origins: Vec<Origin>,

	/// The byte each list of names goes in at, in the order of the options, the text holds none of the names
	pub(crate) slots: Vec<usize>,

	/// Whether the screen carries its style codes
	pub(crate) styled: bool,
}

impl Screen {
	/// The screen as cfonts fills it: the source of a `Screen` of `fill.rs` that holds the text, the slots
	/// and the way this screen writes a name, and reads the names of its lists from `lists`
	pub(crate) fn source(&self, lists: &str) -> String {
		let [open, close] = if self.styled { [INPUT, INPUT_END] } else { [""; 2] };
		// where a line is full the comma gives its blank up for the lead of the next line
		let wrap = format!("{}{VALUE_LEAD}", NAMES_COMMA.trim_end());

		format!(
			"Screen {{ text: {:?}, slots: &{:?}, lists: {lists}, open: {open:?}, close: {close:?}, \
			 comma: {NAMES_COMMA:?}, wrap: {wrap:?}, width: {SCREEN_WIDTH} }}",
			self.text, self.slots
		)
	}
}

/// The help screen as it is written, section by section
pub(crate) struct Help<'a> {
	docs: &'a Docs,
	styled: bool,
	text: String,
	origins: Vec<Origin>,
	slots: Vec<usize>,
}

impl<'a> Help<'a> {
	/// Renders the screen below the banner, with its style codes or without any
	pub(crate) fn screen(docs: &'a Docs, styled: bool) -> Screen {
		let mut help = Self { docs, styled, text: String::new(), origins: Vec::new(), slots: Vec::new() };

		help.head();
		let blocks = docs
			.options
			.iter()
			.map(|option| {
				let start = help.text.len();
				help.option(option);
				let block = start..help.text.len();
				help.text.push_str("\n\n");

				block
			})
			.collect();
		help.environment();
		help.examples();

		Screen { text: help.text, blocks, origins: help.origins, slots: help.slots, styled }
	}

	/// Remembers that what was written at `place` starts here
	fn origin(&mut self, place: usize) {
		self.origins.push(Origin { at: self.text.len(), place });
	}

	/// A style code on a styled screen, nothing on a plain one
	fn code(&self, code: &'static str) -> &'static str {
		if self.styled { code } else { "" }
	}

	/// Writes a code, when the screen is styled
	fn style(&mut self, code: &'static str) {
		let code = self.code(code);
		self.text.push_str(code);
	}

	/// A section title in bold
	fn title(&mut self, title: &str) {
		self.style(BOLD);
		self.text.push_str(title);
		self.style(BOLD_END);
	}

	/// One text, every marker as the code that switches its style
	fn words(&mut self, text: &Text) {
		self.origin(text.place);
		for part in &text.parts {
			match part {
				Part::Words(words) => self.text.push_str(words),
				Part::Open(Mark::Strong) => self.style(BOLD),
				Part::Close(Mark::Strong) => self.style(BOLD_END),
				Part::Open(Mark::Emphasis) => self.style(UNDERLINE),
				Part::Close(Mark::Emphasis) => self.style(UNDERLINE_END),
				Part::Open(Mark::Code) => self.style(INPUT),
				Part::Close(Mark::Code) => self.style(INPUT_END),
			}
		}
	}

	/// Something the user types, in the input colors
	fn input(&mut self, lead: &str, input: &str) {
		self.style(INPUT);
		self.text.push_str(lead);
		self.text.push_str(input);
		self.style(INPUT_END);
	}

	/// The prompt one indent in from where its line stands, its sign in bold, and the space in front of the command
	fn prompt(&mut self) {
		self.text.push_str(INDENT);
		self.style(BOLD);
		self.text.push_str(PROMPT);
		self.style(RESET);
		self.text.push(' ');
	}

	/// Lines one below the other, every one after the first behind `lead`
	fn lines(&mut self, lines: &[Text], lead: &str) {
		for (index, line) in lines.iter().enumerate() {
			if index > 0 {
				self.text.push_str(lead);
			}
			self.words(line);
		}
	}

	/// The name, the synopsis, the description and the title of the options
	fn head(&mut self) {
		let docs = self.docs;

		self.title(NAME);
		self.text.push('\n');
		self.text.push_str(INDENT);
		self.style(BOLD);
		self.words(&docs.name);
		self.style(BOLD_END);
		self.text.push_str(" — ");
		self.words(&docs.tagline);
		self.text.push_str("\n\n");

		for (title, lines) in [(SYNOPSIS, &docs.synopsis), (DESCRIPTION, &docs.description)] {
			self.title(title);
			self.text.push('\n');
			for line in lines {
				self.text.push_str(INDENT);
				self.words(line);
				self.text.push('\n');
			}
			self.text.push('\n');
		}

		self.title(OPTIONS);
		self.text.push('\n');
	}

	/// One option's block: its flags, its title, then scope, description, values and examples, each where it has any
	fn option(&mut self, option: &DocOption) {
		self.text.push_str(INDENT);
		self.origin(option.place);
		self.input("--", &option.long);
		for short in &option.shorts {
			self.text.push_str(", ");
			self.input("-", short);
		}

		self.text.push_str(LINE_LEAD);
		self.style(BOLD);
		self.words(&option.title);
		self.style(RESET);

		if !option.scope.is_empty() {
			self.text.push_str(LINE_LEAD);
			self.style(ITALIC);
			self.lines(&option.scope, LINE_LEAD);
			self.style(RESET);
		}

		if !option.description.is_empty() {
			self.text.push_str(LINE_LEAD);
			self.lines(&option.description, LINE_LEAD);
		}

		if option.values.takes_value() {
			self.text.push('\n');
			self.text.push_str(LINE_LEAD);
			self.text.push_str(VALUES_LABEL);
			self.text.push_str(VALUE_LEAD);
			self.values(&option.values);
		}

		self.text.push('\n');
		self.text.push_str(LINE_LEAD);
		self.text.push_str(EXAMPLES_LABEL);
		for example in &option.examples {
			self.text.push_str(LINE_LEAD);
			self.prompt();
			self.words(example);
		}
	}

	/// What an option takes: the slot its names go into, which cfonts fills, or its line of sample values
	fn values(&mut self, values: &Values) {
		match values {
			Values::None => {}
			Values::Free(text) => self.words(text),
			Values::Names(..) => self.slots.push(self.text.len()),
		}
	}

	/// Every variable in bold on the help indent, its lines one indent deeper and a deeper line one further
	fn environment(&mut self) {
		let docs = self.docs;

		self.title(ENVIRONMENT);
		self.text.push('\n');
		for variable in &docs.environment {
			self.text.push_str(INDENT);
			self.style(BOLD);
			self.words(&variable.name);
			self.style(BOLD_END);
			for line in &variable.lines {
				self.text.push_str(LINE_LEAD);
				if line.deeper {
					self.text.push_str(INDENT);
				}
				self.words(&line.text);
			}
			self.text.push_str("\n\n");
		}
	}

	/// Every group behind its comment in italics, a command behind the prompt, continued lines under its first word
	fn examples(&mut self) {
		let docs = self.docs;
		let continued = format!("\n{INDENT}{PROMPT_CONTINUATION}");

		self.title(EXAMPLES);
		for example in &docs.examples {
			self.text.push('\n');
			self.text.push_str(INDENT);
			self.style(ITALIC);
			self.text.push_str("# ");
			self.words(&example.comment);
			self.style(RESET);
			self.text.push('\n');

			for command in &example.commands {
				self.prompt();
				self.lines(command, &continued);
				self.text.push('\n');
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::cli::source::Marks;

	/// Styled text with every code of the screen removed
	fn stripped(styled: &str) -> String {
		[BOLD, BOLD_END, UNDERLINE, UNDERLINE_END, ITALIC, INPUT, INPUT_END, RESET]
			.iter()
			.fold(styled.to_string(), |text, code| text.replace(code, ""))
	}

	#[test]
	fn the_plain_screen_lays_every_section_out_in_place() {
		let screen = Help::screen(&Docs::fixture(), false);

		assert_eq!(
			screen.text,
			concat!(
				"NAME\n",
				"    cfonts — Sexy fonts for the console\n",
				"\n",
				"SYNOPSIS\n",
				"    cfonts <text> [options]\n",
				"    cfonts --help\n",
				"\n",
				"DESCRIPTION\n",
				"    Render text\n",
				"    Use --next for another block\n",
				"\n",
				"OPTIONS\n",
				"    --align, -a\n",
				"        Align the output\n",
				"        This will apply globally\n",
				"        0 is no alignment\n",
				"\n",
				"        Possible arguments:\n",
				"            \n",
				"\n",
				"        Examples:\n",
				"            $ cfonts hello --align center\n",
				"            $ cfonts hi --align right\n",
				"\n",
				"    --version, -v, -V\n",
				"        Print the version and exit\n",
				"\n",
				"        Examples:\n",
				"            $ cfonts --version\n",
				"\n",
				"ENVIRONMENT\n",
				"    FORCE_COLOR\n",
				"        Override NO_COLOR\n",
				"            TERM, CI\n",
				"\n",
				"EXAMPLES\n",
				"    # the default font\n",
				"    $ cfonts hello\n",
				"\n",
				"    # two blocks\n",
				"    $ cfonts a \\\n",
				"      --next b\n",
				"    $ cfonts --demo\n",
			)
		);
	}

	#[test]
	fn a_styled_option_block_carries_every_code_in_its_place() {
		// the title bold, every flag an input, the scope in italics, an input inside it ending only its own colors,
		// nothing where the names of the values go, and the prompt sign bold
		let screen = Help::screen(&Docs::fixture(), true);
		let block = &screen.text[screen.blocks[0].clone()];

		assert_eq!(
			block,
			format!(
				"    {INPUT}--align{INPUT_END}, {INPUT}-a{INPUT_END}\
				 \n        {BOLD}Align the output{RESET}\
				 \n        {ITALIC}This will apply globally{RESET}\
				 \n        {INPUT}0{INPUT_END} is no alignment\
				 \n\
				 \n        Possible arguments:\
				 \n            \
				 \n\
				 \n        Examples:\
				 \n            {BOLD}${RESET} cfonts hello --align center\
				 \n            {BOLD}${RESET} cfonts hi --align right"
			)
		);
	}

	#[test]
	fn the_styled_sections_end_every_style_with_its_own_code() {
		let screen = Help::screen(&Docs::fixture(), true);

		assert!(screen.text.starts_with(&format!("{BOLD}NAME{BOLD_END}\n    {BOLD}cfonts{BOLD_END} — Sexy fonts")));
		assert!(screen.text.contains(&format!(
			"\n    {BOLD}cfonts{BOLD_END} <{UNDERLINE}text{UNDERLINE_END}> [{UNDERLINE}options{UNDERLINE_END}]\n"
		)));
		assert!(screen.text.contains(&format!("\n    Use {INPUT}--next{INPUT_END} for another block\n")));
		assert!(screen.text.contains(&format!(
			"{BOLD}ENVIRONMENT{BOLD_END}\n    {BOLD}FORCE_COLOR{BOLD_END}\n        Override {INPUT}NO_COLOR{INPUT_END}"
		)));
		assert!(screen.text.contains(&format!("{BOLD}EXAMPLES{BOLD_END}\n    {ITALIC}# the default font{RESET}\n")));
	}

	#[test]
	fn the_styled_screen_differs_from_the_plain_one_only_by_its_codes() {
		let styled = Help::screen(&Docs::fixture(), true);
		let plain = Help::screen(&Docs::fixture(), false);

		assert!(!plain.text.contains('\x1B'));
		assert_eq!(stripped(&styled.text), plain.text);
	}

	#[test]
	fn every_block_is_the_option_alone_without_the_blank_line_behind_it() {
		for styled in [true, false] {
			let screen = Help::screen(&Docs::fixture(), styled);

			assert_eq!(screen.blocks.len(), 2);
			for (block, flags) in screen.blocks.iter().zip(["--align, -a", "--version, -v, -V"]) {
				let text = stripped(&screen.text[block.clone()]);

				assert!(text.starts_with(&format!("    {flags}\n")), "{text:?}");
				assert!(!text.ends_with('\n'), "{text:?}");
				assert_eq!(&screen.text[block.end..block.end + 2], "\n\n");
			}
		}
	}

	#[test]
	fn the_screen_remembers_where_every_text_and_flag_line_starts() {
		let mut docs = Docs::fixture();
		docs.options[0].place = 3;
		docs.options[0].description = vec![Text::read("`0` is no alignment", Marks::All, 4).expect("the backticks close")];

		for styled in [true, false] {
			let screen = Help::screen(&docs, styled);
			let starts = |place: usize| -> Vec<String> {
				screen
					.origins
					.iter()
					.filter(|origin| origin.place == place)
					.map(|origin| stripped(&screen.text[origin.at..]).chars().take(7).collect())
					.collect()
			};

			assert_eq!(starts(3), ["--align"]);
			assert_eq!(starts(4), ["0 is no"]);
		}
	}

	#[test]
	fn a_list_of_names_leaves_a_slot_behind_the_lead_of_a_value() {
		let mut docs = Docs::fixture();
		docs.options[1].values = Values::Names(1, 0);

		for styled in [true, false] {
			let screen = Help::screen(&docs, styled);

			// one slot for every list, in the order of the options, each inside the block of its option
			assert_eq!(screen.slots.len(), 2);
			for (slot, block) in screen.slots.iter().zip(&screen.blocks) {
				assert!(block.contains(slot), "{slot} in {block:?}");
				assert!(screen.text[..*slot].ends_with("Possible arguments:\n            "));
				assert!(screen.text[*slot..].starts_with("\n\n        Examples:"));
			}
		}
	}

	#[test]
	fn an_option_that_lists_no_names_leaves_no_slot() {
		let mut docs = Docs::fixture();
		docs.options[0].values =
			Values::Free(Text::read("`0`, `10`, `20`...", Marks::All, 0).expect("the backticks close"));

		assert!(Help::screen(&docs, false).slots.is_empty());
	}

	#[test]
	fn a_screen_tells_cfonts_its_text_its_slots_and_the_way_it_writes_a_name() {
		let plain = Help::screen(&Docs::fixture(), false);
		let styled = Help::screen(&Docs::fixture(), true);

		assert_eq!(
			plain.source("&LISTS"),
			format!(
				"Screen {{ text: {:?}, slots: &{:?}, lists: &LISTS, open: \"\", close: \"\", \
				 comma: \", \", wrap: \",\\n            \", width: 80 }}",
				plain.text, plain.slots
			)
		);
		// a styled screen sets a name between the codes of an input, the comma and the line break stay bare
		assert_eq!(
			styled.source("&LISTS"),
			format!(
				"Screen {{ text: {:?}, slots: &{:?}, lists: &LISTS, open: {INPUT:?}, close: {INPUT_END:?}, \
				 comma: \", \", wrap: \",\\n            \", width: 80 }}",
				styled.text, styled.slots
			)
		);
	}

	#[test]
	fn a_line_of_sample_values_prints_as_written() {
		let mut docs = Docs::fixture();
		docs.options[0].values =
			Values::Free(Text::read("`0`, `10`, `20`...", Marks::All, 0).expect("the backticks close"));

		let plain = Help::screen(&docs, false);
		let styled = Help::screen(&docs, true);

		assert!(plain.text.contains("\n        Possible arguments:\n            0, 10, 20...\n"));
		assert!(styled.text.contains(&format!("{INPUT}0{INPUT_END}, {INPUT}10{INPUT_END}, {INPUT}20{INPUT_END}...")));
	}

	#[test]
	fn an_option_without_scope_description_or_values_skips_their_lines() {
		let screen = Help::screen(&Docs::fixture(), false);
		let block = &screen.text[screen.blocks[1].clone()];

		assert_eq!(
			block,
			concat!(
				"    --version, -v, -V\n",
				"        Print the version and exit\n",
				"\n",
				"        Examples:\n",
				"            $ cfonts --version",
			)
		);
	}
}
