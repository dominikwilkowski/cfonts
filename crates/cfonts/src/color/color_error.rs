//! The ways a color value can be wrong
//!
//! [`ColorError`] is what every reader of a color value returns:
//! - a hex value, [`Rgb::from_hex`](crate::Rgb::from_hex)
//! - one color by name or hex value, `"red".parse::<Color>()`
//! - a whole value with its delimiters, `"red-blue".parse::<ColorOption>()`
//!
//! The command line prints the sentence as the cause under its own error,
//! the npm package throws it with the refused input in front

use std::{
	error::Error,
	fmt::{self, Debug, Display, Formatter},
};

use crate::color::GradientPreset;

/// The error for color values that cannot be parsed
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorError {
	/// A hex color holds exactly three or six hex digits after the optional `#`
	HexLength(usize),

	/// A hex color can only hold hex digits
	HexCharacter,

	/// A transition gradient holds at least two stops
	TransitionStops(usize),

	/// A color is either a color name or a hex value
	UnknownColor,

	/// A gradient stop is any color name or a hex value except `system` and `candy`, those two do not blend
	NotAGradientStop,

	/// A color value uses one kind of delimiter, this one mixes two
	MixedDelimiters,

	/// A delimiter with nothing on one side
	EmptySegment,

	/// A dash gradient holds exactly two colors, carries the count given
	TwoStopCount(usize),

	/// A preset stands alone, carries the preset that was put into a list or among stops
	PresetNotAlone(GradientPreset),

	/// A background takes one color, a gradient or a preset, a comma list fills no rows
	BackgroundList,
}

impl Display for ColorError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		match self {
			Self::HexLength(length) => {
				write!(f, "A hex color holds exactly three or six hex digits, this one holds {length}")
			}
			Self::HexCharacter => write!(f, "A hex color can only hold hex digits 0-9 and A-F"),
			Self::TransitionStops(count) => {
				write!(f, "A transition gradient holds at least two stops, this one holds {count}")
			}
			Self::UnknownColor => write!(f, "A color is either a color name or a hex value like #ff8800"),
			Self::NotAGradientStop => {
				write!(f, "A gradient stop is any color name or a hex value like #ff8800 except system and candy")
			}
			Self::MixedDelimiters => {
				write!(
					f,
					"A color value uses one kind of delimiter, commas for a list, a dash for a gradient or colons for a transition"
				)
			}
			Self::EmptySegment => write!(f, "Every comma, dash or colon needs a color on both sides"),
			Self::TwoStopCount(count) => write!(f, "A gradient holds exactly two colors, this one holds {count}"),
			Self::PresetNotAlone(preset) => {
				write!(f, "A preset stands alone, {} cannot join a list or a gradient", preset.name())
			}
			Self::BackgroundList => write!(f, "A background takes one color, a gradient or a preset, not a list"),
		}
	}
}

impl Error for ColorError {}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_carried_attributes_reach_the_message() {
		assert!(ColorError::TwoStopCount(3).to_string().contains('3'));
		assert!(ColorError::PresetNotAlone(GradientPreset::Bisexual).to_string().contains("bisexual"));
	}
}
