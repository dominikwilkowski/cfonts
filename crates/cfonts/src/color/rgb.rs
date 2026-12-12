//! One color as three channels, and what it is worth where fewer colors exist
//!
//! [`Rgb`] reads and writes hex values and levels itself down to the palettes a terminal may be held to:
//! - the 256 color palette, the 6×6×6 cube against the gray ramp, the nearer one by squared distance
//! - the sixteen named colors, by the hand curated table in `nearest_named`
//!
//! Its way into hue space for gradients, `to_hsv`, sits in `gradient.rs` beside the types it converts to

use std::fmt::Debug;

use crate::color::{ColorError, ColorLevel, Value};

/// An RGB color value
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
	pub red: u8,
	pub green: u8,
	pub blue: u8,
}

impl Rgb {
	/// Parses a `#rgb` or `#rrggbb` hex color, the leading `#` is optional
	pub fn from_hex(hex: &str) -> Result<Self, ColorError> {
		let clean = hex.strip_prefix('#').unwrap_or(hex);

		if !clean.bytes().all(|byte| byte.is_ascii_hexdigit()) {
			return Err(ColorError::HexCharacter);
		}

		// every byte is a hex digit here, so the byte count is the digit count
		let [red, green, blue] = match clean.as_bytes() {
			// a short digit stands for itself twice, `f` is `ff`
			[red, green, blue] => [red, green, blue].map(|digit| Self::hex_value(*digit) * 0x11),
			[red_high, red_low, green_high, green_low, blue_high, blue_low] => {
				[[red_high, red_low], [green_high, green_low], [blue_high, blue_low]]
					.map(|[high, low]| (Self::hex_value(*high) << 4) | Self::hex_value(*low))
			}
			digits => return Err(ColorError::HexLength(digits.len())),
		};

		Ok(Self { red, green, blue })
	}

	/// The lowercase `#rrggbb` form of this color
	pub fn to_hex(self) -> String {
		let mut hex = String::with_capacity(7);
		self.push_hex(false, &mut hex);
		hex
	}

	/// The shortest CSS form of this color: `#rgb` when every channel repeats its nibble, `#rrggbb` otherwise
	pub fn to_css_hex(self) -> String {
		let mut hex = String::with_capacity(7);
		self.push_css_hex(&mut hex);
		hex
	}

	/// Writes the shortest CSS form of this color straight into `out`, so a gradient formats no string per column
	pub(crate) fn push_css_hex(self, out: &mut String) {
		let short = [self.red, self.green, self.blue].iter().all(|channel| channel >> 4 == channel & 0x0f);
		self.push_hex(short, out);
	}

	/// Writes `#` and the lowercase hex digits of every channel, one digit per channel when `short`
	fn push_hex(self, short: bool, out: &mut String) {
		out.push('#');
		for channel in [self.red, self.green, self.blue] {
			if !short {
				out.push(Self::hex_digit(channel >> 4));
			}
			out.push(Self::hex_digit(channel & 0x0f));
		}
	}

	/// The digits of lowercase hexadecimal notation, indexed by their value
	const HEX_DIGITS: &'static [u8; 16] = b"0123456789abcdef";

	/// One hexadecimal digit, `value` is below 16
	fn hex_digit(value: u8) -> char {
		char::from(Self::HEX_DIGITS[usize::from(value)])
	}

	/// The value of one hexadecimal digit in either case, `digit` is an ASCII hex digit
	fn hex_value(digit: u8) -> u8 {
		match digit {
			b'0'..=b'9' => digit - b'0',
			_ => digit.to_ascii_lowercase() - b'a' + 10,
		}
	}

	/// The nearest ANSI 256 palette index: the 6×6×6 cube with a grayscale ramp
	///
	/// The cube and the nearest gray entry compete by squared distance
	/// ties go to the lower cube level, the lower gray entry, and the cube over the ramp
	pub fn ansi256_index(self) -> u8 {
		let levels = [self.red, self.green, self.blue].map(Self::cube_level);
		let cube_distance = self.distance_to(Self::cube_entry(levels));

		let gray_index = Self::gray_entry(u32::from(self.red) + u32::from(self.green) + u32::from(self.blue));
		let gray_distance = self.distance_to(Self::ramp_entry(gray_index));

		if gray_distance < cube_distance {
			232 + gray_index
		} else {
			let [red_level, green_level, blue_level] = levels;

			(16 + 36 * red_level + 6 * green_level + blue_level) as u8
		}
	}

	/// The six values one cube channel can take
	pub(crate) const CUBE_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];

	/// The cube's color at one level per channel
	fn cube_entry([red, green, blue]: [usize; 3]) -> Self {
		Self { red: Self::CUBE_LEVELS[red], green: Self::CUBE_LEVELS[green], blue: Self::CUBE_LEVELS[blue] }
	}

	/// The gray ramp's color at one entry, `entry` is below 24
	fn ramp_entry(entry: u8) -> Self {
		let gray = 8 + 10 * entry;

		Self { red: gray, green: gray, blue: gray }
	}

	/// The RGB value of one ANSI 256 palette index
	///
	/// The sixteen low entries carry the named colors' table values, the cube and the gray ramp are exact,
	/// so every cube and gray index round trips through [`ansi256_index`](Self::ansi256_index)
	pub fn from_ansi256_index(index: u8) -> Self {
		match index {
			0..=15 => Value::NAMED_VALUES[usize::from(index)].to_rgb().expect("every named color carries an RGB value"),
			16..=231 => {
				let cube = usize::from(index - 16);

				Self::cube_entry([cube / 36, cube / 6 % 6, cube % 6])
			}
			232..=255 => Self::ramp_entry(index - 232),
		}
	}

	/// This color as the value a palette of one support level can show
	///
	/// Full support keeps the value, the 256 color palette gives its nearest entry
	/// and the sixteen colors give the table value of the nearest named color
	pub fn at_level(self, level: ColorLevel) -> Self {
		match level {
			ColorLevel::TrueColor => self,
			ColorLevel::Ansi256 => Self::from_ansi256_index(self.ansi256_index()),
			ColorLevel::Basic => self.nearest_named().to_rgb().expect("the nearest named color always carries an RGB value"),
		}
	}

	/// The nearest cube level, the range edges sit at the midpoints and give ties to the lower level
	pub(crate) fn cube_level(channel: u8) -> usize {
		match channel {
			0..=47 => 0,
			48..=115 => 1,
			116..=155 => 2,
			156..=195 => 3,
			196..=235 => 4,
			_ => 5,
		}
	}

	/// The nearest entry of the gray ramp for a channel sum, the ramp holds 24 grays at 8 + 10n
	///
	/// The squared distance of one gray to a color is a parabola in the gray with its minimum at a third of the sum,
	/// so the nearest entry is the one whose gray is closest to that mean
	/// Entry n is closer than entry n + 1 while the sum is below 30n + 39, at that sum both are equally close
	/// and the lower entry wins, so entry n takes every sum from 30n + 10 to 30n + 39,
	/// which is (sum - 10) / 30 in integer division with the ends held to the ramp
	pub(crate) fn gray_entry(sum: u32) -> u8 {
		(sum.saturating_sub(10) / 30).min(23) as u8
	}

	/// The squared distance between one channel and one palette value
	pub(crate) fn channel_distance(channel: u8, value: u8) -> u32 {
		let difference = u32::from(channel.abs_diff(value));
		difference * difference
	}

	/// The squared distance between this color and one palette color, summed over the channels
	fn distance_to(self, palette: Self) -> u32 {
		Self::channel_distance(self.red, palette.red)
			+ Self::channel_distance(self.green, palette.green)
			+ Self::channel_distance(self.blue, palette.blue)
	}

	/// The closest of the sixteen named colors, hand curated, the one table both color layers read
	pub(crate) fn nearest_named(self) -> Value {
		match self.ansi256_index() {
			16 => Value::Black,
			17..=19 => Value::Blue,
			20..=21 | 25..=27 => Value::BlueBright,
			22..=24
			| 58..=60
			| 64..=66
			| 94..=95
			| 100..=102
			| 106..=108
			| 130..=131
			| 136..=138
			| 142..=144
			| 148..=151
			| 172..=174
			| 178..=181
			| 184..=189 => Value::Yellow,
			28..=30 | 34..=36 | 70..=72 | 76..=79 | 112..=114 => Value::Green,
			31..=33
			| 37..=39
			| 44..=45
			| 61..=63
			| 67..=69
			| 73..=75
			| 80..=81
			| 103..=105
			| 109..=111
			| 115..=117
			| 152..=153 => Value::Cyan,
			40..=43 | 46..=49 | 82..=85 | 118..=120 | 154..=157 => Value::GreenBright,
			50..=51 | 86..=87 | 121..=123 | 158..=159 => Value::CyanBright,
			52..=54 | 88..=90 | 124..=126 | 166..=168 => Value::Red,
			55..=57 | 91..=93 | 96..=99 | 127..=129 | 132..=135 | 139..=141 | 145..=147 | 169..=171 | 175..=177 => {
				Value::Magenta
			}
			160..=163 | 196..=199 | 202..=205 | 208..=211 => Value::RedBright,
			164..=165 | 182..=183 | 200..=201 | 206..=207 | 212..=213 | 218..=219 => Value::MagentaBright,
			190..=193 | 214..=217 | 220..=228 => Value::YellowBright,
			194..=195 | 229..=231 | 253..=255 => Value::WhiteBright,
			232..=239 => Value::Black,
			240..=246 => Value::Gray,
			247..=252 => Value::White,
			// ansi256_index never yields the 16 base palette entries
			0..=15 => unreachable!("The 6×6×6 cube and grayscale ramp start at index 16"),
		}
	}

	/// The closest ANSI 16 foreground sequence
	pub fn ansi16_sgr(self) -> &'static str {
		self.nearest_named().ansi16_sgr().expect("the nearest named color always carries a code")
	}

	/// The closest ANSI 16 background sequence
	pub fn ansi16_background_sgr(self) -> &'static str {
		self.nearest_named().ansi16_background_sgr().expect("the nearest named color always carries a code")
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// Rgb::from_hex

	#[test]
	fn from_hex_parses_the_forms() {
		assert_eq!(Rgb::from_hex("#000000"), Ok(Rgb { red: 0, green: 0, blue: 0 }));
		assert_eq!(Rgb::from_hex("#ffffff"), Ok(Rgb { red: 255, green: 255, blue: 255 }));
		assert_eq!(Rgb::from_hex("#00ffff"), Ok(Rgb { red: 0, green: 255, blue: 255 }));
		assert_eq!(Rgb::from_hex("#ff00ff"), Ok(Rgb { red: 255, green: 0, blue: 255 }));
		assert_eq!(Rgb::from_hex("ff8800"), Ok(Rgb { red: 255, green: 136, blue: 0 }));
	}

	#[test]
	fn from_hex_expands_the_three_digit_shorthand() {
		assert_eq!(Rgb::from_hex("#f80"), Ok(Rgb { red: 255, green: 136, blue: 0 }));
		assert_eq!(Rgb::from_hex("#000"), Ok(Rgb { red: 0, green: 0, blue: 0 }));
	}

	#[test]
	fn from_hex_rejects_everything_but_three_and_six_digits() {
		assert_eq!(Rgb::from_hex("#"), Err(ColorError::HexLength(0)));
		assert_eq!(Rgb::from_hex("#f"), Err(ColorError::HexLength(1)));
		assert_eq!(Rgb::from_hex("#f8"), Err(ColorError::HexLength(2)));
		assert_eq!(Rgb::from_hex("#ffff"), Err(ColorError::HexLength(4)));
		assert_eq!(Rgb::from_hex("#fffff"), Err(ColorError::HexLength(5)));
		assert_eq!(Rgb::from_hex("#ffffffff"), Err(ColorError::HexLength(8)));
	}

	#[test]
	fn from_hex_rejects_non_hex_characters() {
		assert_eq!(Rgb::from_hex("#zzffff"), Err(ColorError::HexCharacter));
		assert_eq!(Rgb::from_hex("#ÿffff"), Err(ColorError::HexCharacter));
	}

	// Rgb::to_hex

	#[test]
	fn to_hex_prints() {
		assert_eq!(Rgb { red: 0, green: 0, blue: 0 }.to_hex(), "#000000");
		assert_eq!(Rgb { red: 255, green: 255, blue: 255 }.to_hex(), "#ffffff");
		assert_eq!(Rgb { red: 127, green: 127, blue: 127 }.to_hex(), "#7f7f7f");
		assert_eq!(Rgb { red: 255, green: 136, blue: 0 }.to_hex(), "#ff8800");
	}

	#[test]
	fn the_hex_digits_match_the_format_macro_for_every_channel_value() {
		// the digits are written by hand, so every channel value is checked against the standard formatting
		for value in 0..=u8::MAX {
			let rgb = Rgb { red: value, green: value / 2, blue: u8::MAX - value };

			assert_eq!(rgb.to_hex(), format!("#{:02x}{:02x}{:02x}", rgb.red, rgb.green, rgb.blue));
		}
	}

	#[test]
	fn the_css_form_shortens_only_when_every_channel_repeats_its_nibble() {
		assert_eq!(Rgb { red: 0, green: 0, blue: 0 }.to_css_hex(), "#000");
		assert_eq!(Rgb { red: 255, green: 255, blue: 255 }.to_css_hex(), "#fff");
		assert_eq!(Rgb { red: 255, green: 136, blue: 0 }.to_css_hex(), "#f80");
		assert_eq!(Rgb { red: 255, green: 204, blue: 0 }.to_css_hex(), "#fc0");
		assert_eq!(Rgb { red: 127, green: 127, blue: 127 }.to_css_hex(), "#7f7f7f");
		assert_eq!(Rgb { red: 1, green: 2, blue: 3 }.to_css_hex(), "#010203");
		assert_eq!(Rgb { red: 234, green: 50, blue: 35 }.to_css_hex(), "#ea3223");
	}

	// Rgb::ansi256_index

	#[test]
	fn ansi256_index_matches() {
		assert_eq!(Rgb { red: 100, green: 200, blue: 100 }.ansi256_index(), 77);
		assert_eq!(Rgb { red: 255, green: 255, blue: 255 }.ansi256_index(), 231);
		assert_eq!(Rgb { red: 0, green: 0, blue: 0 }.ansi256_index(), 16);
		assert_eq!(Rgb { red: 167, green: 5, blue: 98 }.ansi256_index(), 125);
	}

	#[test]
	fn cube_levels_split_at_the_midpoints() {
		for (channel, level) in [
			(0, 0),
			(47, 0),
			(48, 1),
			(95, 1),
			(115, 1),
			(116, 2),
			(155, 2),
			(156, 3),
			(195, 3),
			(196, 4),
			(235, 4),
			(236, 5),
			(255, 5),
		] {
			assert_eq!(Rgb::cube_level(channel), level, "{channel}");
		}
	}

	#[test]
	fn channel_distances_are_squared_and_symmetric() {
		assert_eq!(Rgb::channel_distance(0, 10), 100);
		assert_eq!(Rgb::channel_distance(10, 0), 100);
		assert_eq!(Rgb::channel_distance(255, 255), 0);
		assert_eq!(Rgb::channel_distance(255, 0), 65025);
	}

	/// The palette rgb behind one reachable ANSI 256 index
	fn palette_entry(index: u8) -> (i32, i32, i32) {
		if index >= 232 {
			let value = 8 + 10 * i32::from(index - 232);
			return (value, value, value);
		}

		let cube = i32::from(index - 16);
		(
			i32::from(Rgb::CUBE_LEVELS[(cube / 36) as usize]),
			i32::from(Rgb::CUBE_LEVELS[(cube / 6 % 6) as usize]),
			i32::from(Rgb::CUBE_LEVELS[(cube % 6) as usize]),
		)
	}

	/// The squared rgb distance to one palette entry
	fn palette_distance(rgb: Rgb, entry: (i32, i32, i32)) -> i32 {
		let red = i32::from(rgb.red) - entry.0;
		let green = i32::from(rgb.green) - entry.1;
		let blue = i32::from(rgb.blue) - entry.2;

		red * red + green * green + blue * blue
	}

	#[test]
	fn ansi256_is_the_nearest_palette_entry() {
		// brute force over every reachable palette entry proves the fast path
		// nearest for a full lattice, tie-breaks included
		for red in (0u8..=255).step_by(15) {
			for green in (0u8..=255).step_by(15) {
				for blue in (0u8..=255).step_by(15) {
					let rgb = Rgb { red, green, blue };
					let chosen = palette_distance(rgb, palette_entry(rgb.ansi256_index()));

					for candidate in 16..=255u8 {
						assert!(
							chosen <= palette_distance(rgb, palette_entry(candidate)),
							"{rgb:?} chose {} but {candidate} is closer",
							rgb.ansi256_index()
						);
					}
				}
			}
		}
	}

	/// The gray entry a search over all 24 distances picks for a color of this channel sum, keeping the first best
	///
	/// The distances of two entries differ only through the channel sum, so one color per sum stands for every color
	/// with that sum
	fn gray_entry_by_search(sum: u32) -> u8 {
		let red = u8::try_from(sum.min(255)).expect("a channel holds up to 255");
		let green = u8::try_from((sum - u32::from(red)).min(255)).expect("a channel holds up to 255");
		let blue = u8::try_from(sum - u32::from(red) - u32::from(green)).expect("three channels hold the sum");
		let mut nearest = 0;
		let mut nearest_distance = u32::MAX;

		for entry in 0..24u8 {
			let gray = 8 + 10 * entry;
			let distance =
				Rgb::channel_distance(red, gray) + Rgb::channel_distance(green, gray) + Rgb::channel_distance(blue, gray);

			if distance < nearest_distance {
				nearest_distance = distance;
				nearest = entry;
			}
		}

		nearest
	}

	#[test]
	fn the_gray_entry_matches_a_search_over_the_ramp_for_every_channel_sum() {
		for sum in 0..=3 * u32::from(u8::MAX) {
			assert_eq!(Rgb::gray_entry(sum), gray_entry_by_search(sum), "sum {sum}");
		}
	}

	// Rgb::from_ansi256_index

	#[test]
	fn every_cube_and_gray_index_round_trips() {
		for index in 16..=255u8 {
			assert_eq!(Rgb::from_ansi256_index(index).ansi256_index(), index, "{index}");
		}
	}

	#[test]
	fn the_sixteen_low_indices_carry_the_table_values() {
		let named = [
			Value::Black,
			Value::Red,
			Value::Green,
			Value::Yellow,
			Value::Blue,
			Value::Magenta,
			Value::Cyan,
			Value::White,
			Value::Gray,
			Value::RedBright,
			Value::GreenBright,
			Value::YellowBright,
			Value::BlueBright,
			Value::MagentaBright,
			Value::CyanBright,
			Value::WhiteBright,
		];

		for (index, color) in named.into_iter().enumerate() {
			assert_eq!(Rgb::from_ansi256_index(index as u8), color.to_rgb().unwrap(), "{index}");
		}
	}

	// Rgb::at_level

	#[test]
	fn at_level_keeps_full_support_and_levels_down_below_it() {
		let near_red = Rgb { red: 224, green: 48, blue: 32 };
		let orange = Rgb { red: 255, green: 136, blue: 0 };

		assert_eq!(near_red.at_level(ColorLevel::TrueColor), near_red);
		assert_eq!(orange.at_level(ColorLevel::Ansi256), Rgb { red: 255, green: 135, blue: 0 });
		assert_eq!(near_red.at_level(ColorLevel::Basic), Value::Red.to_rgb().unwrap());
	}

	// Rgb::ansi16_sgr

	#[test]
	fn ansi16_sgr_matches() {
		// index 16 is the cube's black: it must paint black, not reset to the default foreground
		assert_eq!(Rgb { red: 0, green: 0, blue: 0 }.ansi16_sgr(), "\x1b[30m");
		assert_eq!(Rgb { red: 255, green: 0, blue: 0 }.ansi16_sgr(), "\x1b[91m");
		assert_eq!(Rgb { red: 255, green: 255, blue: 0 }.ansi16_sgr(), "\x1b[93m");
		assert_eq!(Rgb { red: 255, green: 255, blue: 255 }.ansi16_sgr(), "\x1b[97m");
		assert_eq!(Rgb { red: 157, green: 5, blue: 98 }.ansi16_sgr(), "\x1b[31m");
	}

	#[test]
	fn bright_magenta_agrees_between_named_and_hex() {
		// the slot value classified through the palette must land on the same
		// code the named color pins
		let hex = Value::MagentaBright.to_rgb().expect("MagentaBright carries a value");
		let named = Value::MagentaBright.ansi16_sgr().expect("MagentaBright has a fixed code");

		assert_eq!(hex.ansi16_sgr(), named);
	}

	// Rgb::nearest_named

	#[test]
	fn rgb_values_level_down_to_the_same_named_color_on_both_layers() {
		let orange = Rgb { red: 255, green: 136, blue: 0 };

		assert_eq!(orange.nearest_named(), Value::RedBright);
		assert_eq!(orange.ansi16_sgr(), "\x1b[91m");
		assert_eq!(orange.ansi16_background_sgr(), "\x1b[101m");
	}
}
