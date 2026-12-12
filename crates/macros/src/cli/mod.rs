//! `cli_docs!`: the macro that holds the options help for the CLI help, the option lookups and the man page
//!
//! - `source` reads the macro input into [`Docs`]
//! - `checks` holds every rule the words follow, a broken rule fails the build at the text breaking it
//! - `fill` fills a help screen or the man page with the names of its lists while cfonts compiles: it is source
//!   for cfonts, which [`Expansion`] pastes into the items, and it is compiled here for its tests alone
//! - `help` lays the words out as the help screen, styled and plain, with a slot where each list of names goes
//! - `man` writes the words as the roff of the man page, with a slot where each list of names goes as well,
//!   what it cannot write fails the build at the macro call
//! - [`Expansion`] writes the items the macro expands to

pub(crate) mod checks;
#[cfg(test)]
mod fill;
mod help;
mod man;
pub(crate) mod source;

use proc_macro::{Delimiter, Group, Punct, Spacing, TokenStream, TokenTree};

use crate::cli::{
	checks::Problem,
	help::{Help, Screen},
	man::Man,
	source::{DocSpans, Docs, Values},
};

/// The module that fills a screen with the names of its lists, as the source the items paste
const FILL: &str = include_str!("fill.rs");

/// The items `cli_docs!` expands to, written as source, all but the names of the listed values,
/// which [`Expansion::names`] writes with the tokens of the docs
///
/// - `fill`, the module that fills a screen with the names of its lists, and its `Screen` by its bare name
/// - `STYLED` and `PLAIN`, the two screens as the macro laid them out, with a slot where each list of names goes
/// - `STYLED_BYTES` and `PLAIN_BYTES`, those screens with the names in their slots, filled while cfonts compiles
/// - `HELP_STYLED` and `HELP_PLAIN`, the whole help screen below the banner as one string each, those bytes as text
/// - `Args::parse`, from a spelling to its option and whether the option takes a value
/// - `Args::help`, one option's block of the help, a slice of the screen so no word is stored twice
/// - `Display` for `Args`, the long name the error messages print
/// - `PAGE`, the man page as the roff writer laid it out, `PAGE_BYTES`, that page with the names in its slots,
///   and `MAN`, those bytes as text: the three a help screen gets, compiled into test builds alone
/// - `VERSION_SLOT` and `DATE_SLOT`, what stands in `MAN` for the version and the date, in test builds alone too
/// - `VALUE_NAMES`, the names of every list, read from the const its path names, and one check per list
pub(crate) struct Expansion<'a> {
	docs: &'a Docs,
	styled: Screen,
	plain: Screen,
	items: String,
}

impl<'a> Expansion<'a> {
	/// Renders both screens and the man page and writes every item but the names of the listed values,
	/// or names what the man page cannot write
	pub(crate) fn write(docs: &'a Docs) -> Result<String, Problem> {
		let mut expansion =
			Self { docs, styled: Help::screen(docs, true), plain: Help::screen(docs, false), items: String::new() };

		expansion.fill();
		expansion.screens();
		expansion.lookups();
		expansion.display();
		expansion.man()?;

		Ok(expansion.items)
	}

	/// One line of source
	fn line(&mut self, line: impl AsRef<str>) {
		self.items.push_str(line.as_ref());
		self.items.push('\n');
	}

	/// The module that fills a screen, the file as it stands
	fn fill(&mut self) {
		self.line("mod fill {");
		self.items.push_str(FILL);
		self.line("}");
		self.line("use fill::Screen;");
	}

	/// The two screens: each as the macro laid it out, the bytes cfonts fills it into, and those bytes as the string
	/// the help prints
	fn screens(&mut self) {
		let screens = [
			("STYLED", self.styled.source("&VALUE_NAMES"), "with the codes that style it"),
			("PLAIN", self.plain.source("&VALUE_NAMES"), "without any style code"),
		];

		for (name, source, codes) in screens {
			self.line(format!(
				"/// The help screen {codes}, as the macro laid it out: a slot stands where a list of names goes"
			));
			self.line(format!("const {name}: Screen = {source};"));
			self.line("/// The bytes of that screen once the names of every list stand in their slots");
			self.line(format!("const {name}_BYTES: [u8; {name}.length()] = {name}.filled();"));
			self.line(format!("/// The help screen below the banner, {codes}"));
			self.line(format!("pub(crate) const HELP_{name}: &str = Screen::text(&{name}_BYTES);"));
		}
	}

	/// `VALUE_NAMES`, the names of every list of values, read from the const each path of the docs names,
	/// and one check per list that holds its names to the rules of the help
	///
	/// The paths go in token for token and each reference borrows the span of its path, so a path that names no const,
	/// or a const that is no list of names, is the compiler's own error at that path in the docs
	/// A check reaches from the first token of its path to the last, so a list that breaks a rule stops the build
	/// at its path as well
	pub(crate) fn names(docs: &Docs, spans: &DocSpans) -> TokenStream {
		let mut lists = TokenStream::new();
		let mut checks = TokenStream::new();

		// in the order of the options, which is the order the screens and the man page keep their slots in
		for option in &docs.options {
			let Values::Names(list, place) = option.values else {
				continue;
			};
			let path = &spans.paths()[list];
			// the place of a path is its first token, a path of one token ends there too
			let first = spans.of(Some(place));
			let last = path.clone().into_iter().last().map_or(first, |token| token.span());

			let mut reference = Punct::new('&', Spacing::Alone);
			reference.set_span(first);
			lists.extend([TokenTree::Punct(reference)]);
			lists.extend(path.clone());
			lists.extend([TokenTree::Punct(Punct::new(',', Spacing::Alone))]);

			// a call is reported from its receiver to its arguments: the two pairs of parentheses borrow the first
			// and the last place of the path, and no name written here borrows one, an editor would follow it there
			let mut receiver = Group::new(Delimiter::Parenthesis, "PLAIN".parse().expect("a name always lexes"));
			receiver.set_span(first);
			let mut arguments = Group::new(Delimiter::Parenthesis, list.to_string().parse().expect("a number always lexes"));
			arguments.set_span(last);
			checks.extend("const _: () =".parse::<TokenStream>().expect("the head of a check always lexes"));
			checks.extend([TokenTree::Group(receiver)]);
			checks.extend(".check".parse::<TokenStream>().expect("a method name always lexes"));
			checks.extend([TokenTree::Group(arguments), TokenTree::Punct(Punct::new(';', Spacing::Alone))]);
		}

		let head = format!(
			"/// The names of the listed values, one list for every option that lists names, in the order of the options\n\
			 const VALUE_NAMES: [&[&str]; {}] =",
			spans.paths().len()
		);
		let mut items: TokenStream = head.parse().expect("the head of the names always lexes");
		items.extend([
			TokenTree::Group(Group::new(Delimiter::Bracket, lists)),
			TokenTree::Punct(Punct::new(';', Spacing::Alone)),
		]);
		items.extend(checks);

		items
	}

	/// `Args::parse` and `Args::help`
	fn lookups(&mut self) {
		let docs = self.docs;

		self.line("impl crate::cli::Args {");
		self.line("/// The option a flag spelling names, and whether that option takes the next word as its value");
		self.line("pub(crate) fn parse(input: &str) -> Option<(Self, bool)> {");
		self.line("match input {");
		for option in &docs.options {
			let spellings: Vec<String> =
				[&option.long].into_iter().chain(&option.shorts).map(|spelling| format!("{spelling:?}")).collect();

			self.line(format!(
				"{} => Some((Self::{}, {})),",
				spellings.join(" | "),
				option.variant,
				option.values.takes_value()
			));
		}
		self.line("_ => None,");
		self.line("}");
		self.line("}");

		self.line("/// This option's block of the help, cut out of the one screen string");
		self.line("pub(crate) fn help(self, colored: bool) -> &'static str {");
		self.line("let (screen, start, end) = match (self, colored) {");
		for (index, option) in docs.options.iter().enumerate() {
			// a block sits where the macro laid it out, the filled screen holds it behind the names in front of it
			let styled = format!(
				"(Self::{}, true) => (HELP_STYLED, const {{ STYLED.at({}) }}, const {{ STYLED.end({}) }}),",
				option.variant, self.styled.blocks[index].start, self.styled.blocks[index].end
			);
			let plain = format!(
				"(Self::{}, false) => (HELP_PLAIN, const {{ PLAIN.at({}) }}, const {{ PLAIN.end({}) }}),",
				option.variant, self.plain.blocks[index].start, self.plain.blocks[index].end
			);

			self.line(styled);
			self.line(plain);
		}
		self.line("};");
		self.line("&screen[start..end]");
		self.line("}");
		self.line("}");
	}

	/// `Display` for `Args`
	fn display(&mut self) {
		let docs = self.docs;

		self.line("/// An option prints as its long name, the way the error messages name it");
		self.line("impl ::std::fmt::Display for crate::cli::Args {");
		self.line("fn fmt(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {");
		// pad, so a width or an alignment in the format string applies to the name the way it does to a `&str`
		self.line("formatter.pad(match self {");
		for option in &docs.options {
			self.line(format!("Self::{} => {:?},", option.variant, option.long));
		}
		self.line("})");
		self.line("}");
		self.line("}");
	}

	/// The man page the way a help screen is written: as the roff writer laid it out with a slot where each list
	/// of names goes, the bytes cfonts fills it into, and those bytes as the string constant the tests hold the
	/// committed page to and write
	/// What stands in the page for the version and for the date follows as two constants, a test replaces those
	fn man(&mut self) -> Result<(), Problem> {
		let (text, slots) = Man::generate(self.docs).map_err(|message| Problem { place: None, message })?;
		let [open, close, comma] = [Man::NAME_OPEN, Man::NAME_CLOSE, Man::NAMES_COMMA];
		// roff fills the lines of the page, no line here is ever full, so `wrap` is never reached and repeats the comma
		let page = format!(
			"const PAGE: Screen = Screen {{ text: {text:?}, slots: &{slots:?}, lists: &VALUE_NAMES, open: {open:?}, \
			 close: {close:?}, comma: {comma:?}, wrap: {comma:?}, width: usize::MAX }};"
		);

		self.line("/// The man page as the roff writer laid it out: a slot stands where a list of names goes");
		self.line("#[cfg(test)]");
		self.line(page);
		self.line("/// The bytes of that page once the names of every list stand in their slots");
		self.line("#[cfg(test)]");
		self.line("const PAGE_BYTES: [u8; PAGE.length()] = PAGE.filled();");
		self.line(format!(
			"/// The man page as roff, `{}` and `{}` stand where the version and the date go",
			Man::VERSION,
			Man::DATE
		));
		self.line("#[cfg(test)]");
		self.line("pub(crate) const MAN: &str = Screen::text(&PAGE_BYTES);");
		self.line("/// The slot of `MAN` the version of the crate is written into");
		self.line("#[cfg(test)]");
		self.line(format!("pub(crate) const VERSION_SLOT: &str = {:?};", Man::VERSION));
		self.line("/// The slot of `MAN` the day the page was written is put into");
		self.line("#[cfg(test)]");
		self.line(format!("pub(crate) const DATE_SLOT: &str = {:?};", Man::DATE));

		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use std::panic;

	use super::*;

	#[test]
	fn the_fill_is_pasted_as_the_module_it_is() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");

		assert!(items.starts_with(&format!("mod fill {{\n{FILL}}}\nuse fill::Screen;\n")), "{items}");
	}

	#[test]
	fn the_screens_are_written_as_laid_out_and_filled_by_what_reads_the_names() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");

		for (name, styled) in [("STYLED", true), ("PLAIN", false)] {
			let screen = Help::screen(&Docs::fixture(), styled).source("&VALUE_NAMES");

			assert!(items.contains(&format!("const {name}: Screen = {screen};\n")), "{items}");
			assert!(items.contains(&format!("const {name}_BYTES: [u8; {name}.length()] = {name}.filled();\n")), "{items}");
			assert!(
				items.contains(&format!("pub(crate) const HELP_{name}: &str = Screen::text(&{name}_BYTES);\n")),
				"{items}"
			);
		}
	}

	#[test]
	fn parse_maps_every_spelling_to_its_option_and_whether_it_takes_a_value() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");

		assert!(items.contains("\"align\" | \"a\" => Some((Self::Align, true)),"), "{items}");
		assert!(items.contains("\"version\" | \"v\" | \"V\" => Some((Self::Version, false)),"), "{items}");
		assert!(items.contains("_ => None,"), "{items}");
	}

	#[test]
	fn help_cuts_every_block_out_of_its_screen() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");
		let screens = [
			(Help::screen(&Docs::fixture(), true), "HELP_STYLED", true),
			(Help::screen(&Docs::fixture(), false), "HELP_PLAIN", false),
		];

		for (screen, name, colored) in screens {
			for (block, variant) in screen.blocks.iter().zip(["Align", "Version"]) {
				let laid_out = name.trim_start_matches("HELP_");
				let arm = format!(
					"(Self::{variant}, {colored}) => ({name}, const {{ {laid_out}.at({}) }}, const {{ {laid_out}.end({}) }}),",
					block.start, block.end
				);

				assert!(items.contains(&arm), "{arm} is missing from {items}");
			}
		}
	}

	#[test]
	fn display_prints_the_long_name() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");

		assert!(items.contains("formatter.pad(match self {"), "{items}");
		assert!(items.contains("Self::Align => \"align\","), "{items}");
		assert!(items.contains("Self::Version => \"version\","), "{items}");
	}

	#[test]
	fn the_man_page_and_its_slots_are_written_for_test_builds_alone() {
		let items = Expansion::write(&Docs::fixture()).expect("the fixture writes as roff");
		let (text, slots) = Man::generate(&Docs::fixture()).expect("the fixture writes as roff");
		let [open, close, comma] = [Man::NAME_OPEN, Man::NAME_CLOSE, Man::NAMES_COMMA];
		let page = format!(
			"#[cfg(test)]\nconst PAGE: Screen = Screen {{ text: {text:?}, slots: &{slots:?}, lists: &VALUE_NAMES, \
			 open: {open:?}, close: {close:?}, comma: {comma:?}, wrap: {comma:?}, width: usize::MAX }};\n"
		);
		let version = format!("#[cfg(test)]\npub(crate) const VERSION_SLOT: &str = {:?};\n", Man::VERSION);
		let date = format!("#[cfg(test)]\npub(crate) const DATE_SLOT: &str = {:?};\n", Man::DATE);

		assert!(items.contains(&page), "{items}");
		assert!(items.contains("#[cfg(test)]\nconst PAGE_BYTES: [u8; PAGE.length()] = PAGE.filled();\n"), "{items}");
		assert!(items.contains("#[cfg(test)]\npub(crate) const MAN: &str = Screen::text(&PAGE_BYTES);\n"), "{items}");
		assert!(items.contains(&version), "{items}");
		assert!(items.contains(&date), "{items}");
	}

	// fill::Screen

	/// A screen of 18 columns with two slots: the first list holds six names, one more than its line holds,
	/// the second holds two
	const PLAIN: fill::Screen = fill::Screen {
		text: "one:\n    \ntwo:\n    \nend",
		slots: &[9, 19],
		lists: &[&["a", "b", "c", "d", "e", "f"], &["left", "right"]],
		open: "",
		close: "",
		comma: ", ",
		wrap: ",\n    ",
		width: 18,
	};

	/// The same screen with a code on either side of every name
	const STYLED: fill::Screen = fill::Screen { open: "<", close: ">", ..PLAIN };

	/// The plain screen filled and checked by the compiler, in a const
	const COMPILED: [u8; PLAIN.length()] = PLAIN.filled();
	const _: () = PLAIN.check(0);

	/// What a line of names wider than the screen stops the build with
	const WIDE: &str = "a line of the names of this list is wider than the screen of the help";

	/// A screen of 80 columns whose one list holds `names`, on a line that reads `values: [` in front of them
	/// and `]` behind
	fn listing(names: &'static [&'static str]) -> fill::Screen {
		fill::Screen { text: "values: []\nend", slots: &[9], lists: Box::leak(Box::new([names])), width: 80, ..PLAIN }
	}

	/// What stops the build when the list at `list` is checked
	fn refused(screen: &fill::Screen, list: usize) -> &'static str {
		let stopped = panic::catch_unwind(|| screen.check(list)).expect_err("the list breaks a rule");

		stopped.downcast_ref::<&str>().copied().expect("a rule stops the build with a sentence")
	}

	#[test]
	fn a_screen_is_filled_with_every_list_in_its_slot_and_breaks_a_line_where_it_is_full() {
		let filled: [u8; 54] = PLAIN.filled();

		assert_eq!(PLAIN.length(), 54);
		assert_eq!(str::from_utf8(&filled), Ok("one:\n    a, b, c, d, e,\n    f\ntwo:\n    left, right\nend"));
	}

	#[test]
	fn a_styled_screen_sets_every_name_between_its_two_codes() {
		let filled: [u8; 70] = STYLED.filled();

		assert_eq!(STYLED.length(), 70);
		assert_eq!(
			str::from_utf8(&filled),
			Ok("one:\n    <a>, <b>, <c>, <d>, <e>,\n    <f>\ntwo:\n    <left>, <right>\nend")
		);
	}

	#[test]
	fn the_compiler_fills_a_screen_the_way_the_tests_do() {
		let filled: [u8; 54] = PLAIN.filled();

		assert_eq!(COMPILED, filled);
		assert_eq!(fill::Screen::text(&COMPILED), "one:\n    a, b, c, d, e,\n    f\ntwo:\n    left, right\nend");
	}

	#[test]
	fn a_line_takes_names_for_as_long_as_it_holds_them() {
		// nine columns hold `    a, b,` and no name more
		let screen = fill::Screen { width: 9, ..PLAIN };
		let filled: [u8; 62] = screen.filled();

		assert_eq!(screen.length(), 62);
		assert_eq!(str::from_utf8(&filled), Ok("one:\n    a, b,\n    c, d,\n    e, f\ntwo:\n    left,\n    right\nend"));
	}

	#[test]
	fn a_line_holds_a_name_together_with_the_comma_that_follows_it() {
		// eight columns hold `    a, b` but not the comma behind it, so every name stands alone,
		// all but the last, which no comma follows
		let lists: &'static [&'static [&'static str]] = &[&["a", "b", "c", "d", "e", "f"], &["ab", "cd"]];
		let screen = fill::Screen { lists, width: 8, ..PLAIN };
		let filled: [u8; 65] = screen.filled();

		assert_eq!(
			str::from_utf8(&filled),
			Ok("one:\n    a,\n    b,\n    c,\n    d,\n    e, f\ntwo:\n    ab,\n    cd\nend")
		);
	}

	#[test]
	fn the_last_name_of_a_list_leaves_room_for_the_text_behind_its_slot() {
		// `values: [left, center]` is 22 columns with its bracket, a screen of 21 holds the names but not the bracket
		let fits: [u8; 26] = fill::Screen { width: 22, ..listing(&["left", "center"]) }.filled();
		let wraps: [u8; 30] = fill::Screen { width: 21, ..listing(&["left", "center"]) }.filled();

		assert_eq!(str::from_utf8(&fits), Ok("values: [left, center]\nend"));
		assert_eq!(str::from_utf8(&wraps), Ok("values: [left,\n    center]\nend"));
	}

	#[test]
	fn a_screen_whose_lines_never_fill_writes_a_list_on_one_line() {
		// the man page is such a screen, roff fills its lines
		let screen = fill::Screen { width: usize::MAX, ..PLAIN };
		let filled: [u8; 50] = screen.filled();

		assert_eq!(str::from_utf8(&filled), Ok("one:\n    a, b, c, d, e, f\ntwo:\n    left, right\nend"));
	}

	#[test]
	fn text_starts_in_front_of_the_list_at_its_first_byte_and_ends_behind_the_list_at_its_last() {
		// the first list takes 20 bytes at byte 9, the second 11 at byte 19
		assert_eq!(
			[PLAIN.at(0), PLAIN.at(9), PLAIN.at(10), PLAIN.at(19), PLAIN.at(20), PLAIN.at(23)],
			[0, 9, 30, 39, 51, 54]
		);

		// text that reaches up to a slot ends behind the names of that slot
		assert_eq!([PLAIN.end(8), PLAIN.end(9), PLAIN.end(18), PLAIN.end(19), PLAIN.end(23)], [8, 29, 38, 50, 54]);
	}

	#[test]
	fn a_screen_without_a_list_is_its_text() {
		let screen = fill::Screen { text: "all of it", slots: &[], lists: &[], ..PLAIN };
		let filled: [u8; 9] = screen.filled();

		assert_eq!(screen.length(), 9);
		assert_eq!(str::from_utf8(&filled), Ok("all of it"));
		assert_eq!([screen.at(4), screen.end(9)], [4, 9]);
	}

	#[test]
	fn a_list_fills_a_slot_at_either_end_of_the_text() {
		let screen = fill::Screen { text: "ab", slots: &[0, 2], lists: &[&["x"], &["y", "z"]], ..PLAIN };
		let filled: [u8; 7] = screen.filled();

		assert_eq!(screen.length(), 7);
		assert_eq!(str::from_utf8(&filled), Ok("xaby, z"));
		// text from byte 0 on starts in front of the list that goes in there, text up to byte 0 ends behind it
		assert_eq!([screen.at(0), screen.end(0), screen.at(2), screen.end(2)], [0, 1, 3, 7]);
	}

	#[test]
	fn a_screen_whose_slots_and_lists_do_not_pair_up_is_refused() {
		// the screen has two lists, so one slot leaves a list over and three leave a slot over
		for slots in [&[9][..], &[9, 19, 23]] {
			let screen = fill::Screen { slots, ..PLAIN };
			let stopped = panic::catch_unwind(|| screen.length()).expect_err("a list or a slot is left over");

			assert_eq!(
				stopped.downcast_ref::<&str>().copied(),
				Some("a screen holds a slot for every list of names and no more")
			);
		}
	}

	#[test]
	#[should_panic(expected = "the screen is as long as its text and the names of its lists")]
	fn a_screen_filled_into_more_bytes_than_it_takes_is_refused() {
		let _: [u8; 55] = PLAIN.filled();
	}

	#[test]
	#[should_panic]
	fn a_screen_filled_into_fewer_bytes_than_it_takes_is_refused() {
		let _: [u8; 53] = PLAIN.filled();
	}

	#[test]
	fn the_filled_bytes_read_as_the_text_they_are() {
		assert_eq!(fill::Screen::text("caf\u{e9} \u{2014} 3d".as_bytes()), "caf\u{e9} \u{2014} 3d");
	}

	#[test]
	#[should_panic(expected = "a screen is text, and so are the names that fill it")]
	fn bytes_that_are_no_text_are_refused() {
		fill::Screen::text(&[b'a', 0xFF]);
	}

	#[test]
	fn a_list_of_words_that_fit_the_screen_passes() {
		// the first line of the first list is `    a, b, c, d, e,`, which takes all 18 columns of the screen
		PLAIN.check(0);
		PLAIN.check(1);
		// the line of the second list is `    left, right`, 15 columns
		fill::Screen { width: 15, ..PLAIN }.check(1);
		// a name of letters and digits is a word, whatever it starts with
		listing(&["3d", "Font3D", "x"]).check(0);
	}

	#[test]
	fn a_list_without_a_name_is_refused() {
		assert_eq!(refused(&listing(&[]), 0), "this list holds no name, drop `values` or name a const that holds names");
	}

	#[test]
	fn an_empty_name_is_refused() {
		assert_eq!(refused(&listing(&["left", ""]), 0), "a name of this list is empty");
	}

	#[test]
	fn a_name_that_holds_more_than_ascii_letters_and_digits_is_refused() {
		for name in ["two words", "a,b", "`left`", "simple-block", "under_score", "gr\u{fc}n", "tab\t"] {
			let names: &'static [&'static str] = Box::leak(Box::new(["left", name]));

			assert_eq!(
				refused(&listing(names), 0),
				"a name of this list holds more than ASCII letters and digits",
				"{name:?}"
			);
		}
	}

	#[test]
	fn a_name_no_line_holds_is_refused() {
		// behind a wrap a line starts at the lead of the wrap: `    a,` then `    bcdefgh`, 11 columns
		let lists: &'static [&'static [&'static str]] = &[&["a", "bcdefgh"], &["left", "right"]];

		fill::Screen { lists, width: 11, ..PLAIN }.check(0);
		assert_eq!(refused(&fill::Screen { lists, width: 10, ..PLAIN }, 0), WIDE);

		// the first name stands behind the text in front of its slot, with the comma that follows it:
		// `values: [left,` is 14 columns
		fill::Screen { width: 14, ..listing(&["left", "center"]) }.check(0);
		assert_eq!(refused(&fill::Screen { width: 13, ..listing(&["left", "center"]) }, 0), WIDE);

		// the last name stands in front of the text behind its slot: `    bcdefgh]` is 12 columns
		fill::Screen { width: 12, ..listing(&["a", "bcdefgh"]) }.check(0);
		assert_eq!(refused(&fill::Screen { width: 11, ..listing(&["a", "bcdefgh"]) }, 0), WIDE);
	}

	#[test]
	fn a_line_is_measured_in_characters_on_the_line_of_its_own_slot() {
		// a character of several bytes is one column: `é — [abc] ü` is 11 columns in 15 bytes
		let screen = fill::Screen { text: "\u{e9} \u{2014} [] \u{fc}\nend", slots: &[8], width: 11, ..listing(&["abc"]) };

		screen.check(0);
		assert_eq!(refused(&fill::Screen { width: 10, ..screen }, 0), WIDE);

		// each list is measured on the line of its own slot: `ab: x` is 5 columns, `c: y` is 4
		let screen = fill::Screen { text: "ab: \nc: \nend", slots: &[4, 8], lists: &[&["x"], &["y"]], width: 4, ..PLAIN };

		screen.check(1);
		assert_eq!(refused(&screen, 0), WIDE);

		// a slot with no text around it is the line of its names
		let screen = fill::Screen { text: "", slots: &[0], width: 4, ..listing(&["left"]) };

		screen.check(0);
		assert_eq!(refused(&fill::Screen { width: 3, ..screen }, 0), WIDE);
	}
}
