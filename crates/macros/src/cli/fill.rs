//! The part of a help screen and of the man page that cfonts writes while it compiles
//!
//! A list of `values` names the const that holds its names, and a macro cannot read a const
//! So the macro lays a screen out with a slot where each list goes and hands it over as a [`Screen`],
//! and the compiler, which can read the const, writes the names into the slots and holds them to their rules
//! The man page is laid out and handed over the same way, so a screen here is a help screen or that page
//!
//! This file is no part of the macro: `cli_docs!` pastes it into its expansion as it stands, as the module `fill`
//! The macro crate compiles it for its tests alone
//! Every function is a `const fn` so that cfonts can run it while it compiles, and a rule a list breaks is a panic,
//! which stops the build

/// The text of a screen with a slot where each list of names goes, the lists, and how a name is written
pub(super) struct Screen {
	/// The text, with nothing where the names go
	pub(super) text: &'static str,

	/// The byte each list goes in at, in the order of the lists
	pub(super) slots: &'static [usize],

	/// The names of each list
	pub(super) lists: &'static [&'static [&'static str]],

	/// What a name stands between: the codes of an input on a styled help screen, the codes of its font on the man page
	pub(super) open: &'static str,
	pub(super) close: &'static str,

	/// What parts a name from the one in front of it, and what does where a line is full
	pub(super) comma: &'static str,
	pub(super) wrap: &'static str,

	/// How many columns a line takes, a line of names breaks so that it stays within them
	pub(super) width: usize,
}

/// The names of one list in the order they are written, and how far the line they stand on has come
struct Names<'a> {
	screen: &'a Screen,
	names: &'static [&'static str],

	/// The name `next` writes
	index: usize,

	/// The columns of the line so far, from the text in front of the slot on
	columns: usize,

	/// The columns `wrap` leaves on the line it ends, and on the line it starts
	full: usize,
	lead: usize,

	/// The columns of the text behind the slot, which stands behind the last name
	behind: usize,
}

impl Names<'_> {
	/// What the next name is written as: what parts it from the name in front of it, then the name between its two codes
	///
	/// A name stands on the line of the name in front of it while that line holds the two and what stands behind
	/// the name: the comma a full line ends on where more names follow, the text behind the slot where none does
	const fn next(&mut self) -> Option<[&'static str; 4]> {
		if self.index == self.names.len() {
			return None;
		}

		let (screen, name) = (self.screen, self.names[self.index]);
		let behind = if self.index + 1 < self.names.len() { self.full } else { self.behind };
		let comma = Screen::columns(screen.comma);
		let gap = if self.index == 0 {
			""
		} else if self.columns + comma + name.len() + behind <= screen.width {
			self.columns += comma;
			screen.comma
		} else {
			self.columns = self.lead;
			screen.wrap
		};

		self.columns += name.len();
		self.index += 1;

		Some([gap, screen.open, name, screen.close])
	}
}

impl Screen {
	/// The names of the list at `list` from the first one on, which carries on the line its slot stands in
	///
	/// That line is measured the way it is written, from the text in front of the slot on to the text behind it,
	/// which holds for a plain screen, where no code stands in a line, and for a line with one slot
	const fn names(&self, list: usize) -> Names<'_> {
		let (text, wrap, slot) = (self.text.as_bytes(), self.wrap.as_bytes(), self.slots[list]);
		let (mut columns, mut behind, mut full, mut lead) = (0, 0, 0, 0);
		let mut byte = slot;

		while byte > 0 && text[byte - 1] != b'\n' {
			byte -= 1;
			columns += Self::column(text[byte]);
		}

		let mut byte = slot;

		while byte < text.len() && text[byte] != b'\n' {
			behind += Self::column(text[byte]);
			byte += 1;
		}

		// what `wrap` holds in front of its line break ends the full line, what it holds behind starts the next
		let mut byte = 0;

		while byte < wrap.len() {
			if wrap[byte] == b'\n' {
				(full, lead) = (lead, 0);
			} else {
				lead += Self::column(wrap[byte]);
			}
			byte += 1;
		}

		Names { screen: self, names: self.lists[list], index: 0, columns, full, lead, behind }
	}

	/// The bytes of the lists that go in before `offset`
	const fn names_before(&self, offset: usize) -> usize {
		let mut bytes = 0;
		let mut list = 0;

		while list < self.slots.len() && self.slots[list] < offset {
			let mut names = self.names(list);

			while let Some([gap, open, name, close]) = names.next() {
				bytes += gap.len() + open.len() + name.len() + close.len();
			}
			list += 1;
		}

		bytes
	}

	/// Where the text from `offset` on starts once the lists are in, in front of the list that goes in at that very byte
	pub(super) const fn at(&self, offset: usize) -> usize {
		offset + self.names_before(offset)
	}

	/// Where the text up to `offset` ends once the lists are in, behind the list that goes in at that very byte too
	pub(super) const fn end(&self, offset: usize) -> usize {
		offset + self.names_before(offset + 1)
	}

	/// The bytes of the screen once every list is in, slots and lists that do not pair up stop the build
	pub(super) const fn length(&self) -> usize {
		assert!(self.slots.len() == self.lists.len(), "a screen holds a slot for every list of names and no more");

		self.end(self.text.len())
	}

	/// Copies `bytes` into the screen from `at` on and says where the next byte goes
	const fn push(screen: &mut [u8], at: usize, bytes: &[u8]) -> usize {
		let (_, free) = screen.split_at_mut(at);
		let (into, _) = free.split_at_mut(bytes.len());
		into.copy_from_slice(bytes);

		at + bytes.len()
	}

	/// The screen with every list in its slot, `LENGTH` is [`Screen::length`]
	pub(super) const fn filled<const LENGTH: usize>(&self) -> [u8; LENGTH] {
		let mut screen = [0; LENGTH];
		let mut text = self.text.as_bytes();
		let mut read = 0;
		let mut at = 0;
		let mut list = 0;

		while list < self.lists.len() {
			// the text between the list before this one and this one, then its names
			let (front, behind) = text.split_at(self.slots[list] - read);
			at = Self::push(&mut screen, at, front);
			(text, read) = (behind, self.slots[list]);

			let mut names = self.names(list);

			while let Some(pieces) = names.next() {
				let mut piece = 0;

				while piece < pieces.len() {
					at = Self::push(&mut screen, at, pieces[piece].as_bytes());
					piece += 1;
				}
			}
			list += 1;
		}
		at = Self::push(&mut screen, at, text);
		assert!(at == LENGTH, "the screen is as long as its text and the names of its lists");

		screen
	}

	/// The filled bytes as the text they are
	pub(super) const fn text(bytes: &'static [u8]) -> &'static str {
		match core::str::from_utf8(bytes) {
			Ok(text) => text,
			Err(_) => panic!("a screen is text, and so are the names that fill it"),
		}
	}

	/// Stops the build when the help cannot write the list at `list`: the list holds no name, a name is empty
	/// or holds more than ASCII letters and digits, or a line of the names takes more columns than the screen has,
	/// which a name does that no line holds
	///
	/// A name counts a column for every byte, which is why it holds ASCII alone
	/// The man page leans on that rule as well: it takes a name as it is written, with nothing escaped
	pub(super) const fn check(&self, list: usize) {
		assert!(!self.lists[list].is_empty(), "this list holds no name, drop `values` or name a const that holds names");

		let mut names = self.names(list);
		// the first name carries on the line its slot stands in, the text behind the slot on the line of the last
		let (mut columns, behind) = (names.columns, names.behind);

		while let Some([gap, _, name, _]) = names.next() {
			let (gap, name) = (gap.as_bytes(), name.as_bytes());
			let mut byte = 0;

			while byte < gap.len() {
				if gap[byte] == b'\n' {
					self.fits(columns);
					columns = 0;
				} else {
					columns += Self::column(gap[byte]);
				}
				byte += 1;
			}

			assert!(!name.is_empty(), "a name of this list is empty");
			let mut byte = 0;

			while byte < name.len() {
				assert!(name[byte].is_ascii_alphanumeric(), "a name of this list holds more than ASCII letters and digits");
				byte += 1;
			}

			columns += name.len();
		}
		self.fits(columns + behind);
	}

	/// Stops the build at a line of names that takes more columns than the screen has
	const fn fits(&self, columns: usize) {
		assert!(columns <= self.width, "a line of the names of this list is wider than the screen of the help");
	}

	/// The columns a byte takes: one, or none where it carries on the character in front of it
	const fn column(byte: u8) -> usize {
		if byte & 0b1100_0000 == 0b1000_0000 { 0 } else { 1 }
	}

	/// The columns a text takes
	const fn columns(text: &str) -> usize {
		let (text, mut columns, mut byte) = (text.as_bytes(), 0, 0);

		while byte < text.len() {
			columns += Self::column(text[byte]);
			byte += 1;
		}

		columns
	}
}
