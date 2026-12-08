//! The problems a command line can have and what cfonts says about each one
//!
//! [`parse_args`](crate::cli::parse_args) decides which problem a command line has,
//! [`ParseError`] holds what follows from it:
//! - whether it warns or aborts
//! - the exit status the process ends with
//! - the error message
//!
//! A message opens with its severity label, and where an option is at fault it ends with the help of that option
//! It comes plain or colored and no line of it is wider than 80 columns
//! A new variant does not compile until severity, exit status, message and the test samples know it

use std::{
	error::Error,
	fmt::{self, Display, Formatter},
	io,
	process::ExitCode,
};

use crate::{
	ColorError,
	cli::{Args, PROMPT_COLORED, PROMPT_PLAIN, Process},
	color::{ANSI_RESET, Value},
};

/// Whether a parse problem aborts the parse or only warns
///
/// Severity reaches consumers positionally: warnings ride [`ParsedArgs::warnings`](crate::cli::ParsedArgs::warnings)
/// and errors return through [`parse_args`](crate::cli::parse_args)'s `Err`, so the type is internal
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) enum ErrorType {
	Warning,
	Error,
}

/// An I/O failure carried as a parse problem
///
/// Equality compares the kind; the OS detail is display-only
#[derive(Debug)]
pub struct StdinError(pub io::Error);

impl PartialEq for StdinError {
	fn eq(&self, other: &Self) -> bool {
		self.0.kind() == other.0.kind()
	}
}

/// Every way one command line can be wrong
///
/// Warnings surface through [`ParsedArgs::warnings`](crate::cli::ParsedArgs::warnings) and keep the parse alive,
/// hard errors abort it and return through [`ParseFailure::error`](crate::cli::ParseFailure::error)
///
/// Messages render through [`Display`], colored when the error stream supports it
#[derive(Debug, PartialEq)]
pub enum ParseError<'a> {
	/// No text arrived by argument or pipe, so there is nothing to style
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let failure = parse_args(&[], terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::NoTextSupplied);
	/// ```
	NoTextSupplied,

	/// A second text source appeared after one was already set, carries the rejected token
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "world"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::TextAlreadySupplied("world"));
	/// ```
	TextAlreadySupplied(&'a str),

	/// A flag token no argument matches, ignored with a warning, carries the token as typed
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--unknown"].map(String::from);
	/// let parsed = parse_args(&args, terminal).unwrap();
	/// assert_eq!(parsed.warnings, vec![ParseError::UnknownFlag("--unknown")]);
	/// ```
	UnknownFlag(&'a str),

	/// A letter in a short flag cluster no argument matches, ignored with a warning
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "-x"].map(String::from);
	/// let parsed = parse_args(&args, terminal).unwrap();
	/// assert_eq!(parsed.warnings, vec![ParseError::UnknownShortFlag('x')]);
	/// ```
	UnknownShortFlag(char),

	/// A bare `--`, ignored with a warning: text is positional, so no end-of-options delimiter exists
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--"].map(String::from);
	/// let parsed = parse_args(&args, terminal).unwrap();
	/// assert_eq!(parsed.warnings, vec![ParseError::DelimiterIgnored]);
	/// ```
	DelimiterIgnored,

	/// A flag that takes a value sat at the end of the command line with none to take
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--font"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::MissingValue(Args::Font));
	/// ```
	MissingValue(Args),

	/// A flag's value failed to parse; `source` names the color cause when there is one
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--font", "nope"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::InvalidValue {
	///         argument: Args::Font,
	///         value: "nope",
	///         source: None,
	///     }
	/// );
	/// ```
	InvalidValue { argument: Args, value: &'a str, source: Option<ColorError> },

	/// A flag's count is past the `u16` every count is, carries the value as typed
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--letter-spacing", "65536"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::ValueTooLarge {
	///         argument: Args::LetterSpacing,
	///         value: "65536",
	///     }
	/// );
	/// ```
	ValueTooLarge { argument: Args, value: &'a str },

	/// A flag that takes a value sat inside a short flag cluster instead of at its end
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "-fs"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::MidClusterArgumentRequired(Args::Font));
	/// ```
	MidClusterArgumentRequired(Args),

	/// A color value with nothing between or beside its delimiters, carries the value as typed
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--colors", "red-"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::EmptyColorSegment {
	///         argument: Args::Color,
	///         value: "red-",
	///     }
	/// );
	/// ```
	EmptyColorSegment { argument: Args, value: &'a str },

	/// A color value that mixes delimiters, so its shape is ambiguous, carries the value as typed
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--colors", "red,blue-green"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::MixedColorDelimiters {
	///         argument: Args::Color,
	///         value: "red,blue-green",
	///     }
	/// );
	/// ```
	MixedColorDelimiters { argument: Args, value: &'a str },

	/// A dash gradient with a stop count other than two, carries the value as typed
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--colors", "red-blue-green"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::TwoStopCount {
	///         argument: Args::Color,
	///         value: "red-blue-green",
	///         count: 3,
	///     }
	/// );
	/// ```
	TwoStopCount { argument: Args, value: &'a str, count: usize },

	/// A preset name inside a color list or among gradient stops, a preset stands alone
	///
	/// ```
	/// # use cfonts::cli::{Args, ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--colors", "pride,red"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(
	///     failure.error,
	///     ParseError::PresetNotAlone {
	///         argument: Args::Color,
	///         value: "pride,red",
	///         preset: "pride",
	///     }
	/// );
	/// ```
	PresetNotAlone { argument: Args, value: &'a str, preset: &'a str },

	/// A background value that lists colors where one color, a gradient or a preset goes, carries the value as typed
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--background", "red,blue"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::BackgroundList("red,blue"));
	/// ```
	BackgroundList(&'a str),

	/// The independent gradient flag without a gradient to modify, ignored with a warning
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--independent-gradient"].map(String::from);
	/// let parsed = parse_args(&args, terminal).unwrap();
	/// assert_eq!(parsed.warnings, vec![ParseError::IndependentGradientIgnored]);
	/// ```
	IndependentGradientIgnored,

	/// A gradient flag that does not exist, since gradients are colors joined by a dash or
	/// colons; carries the flag's spelling without its dashes
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--gradient", "red,blue"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::GradientFlagMoved("gradient"));
	/// ```
	GradientFlagMoved(&'a str),

	/// A stdin flag asked for piped text but the pipe was empty
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// let pipe = StdinProvider { interactive: false, read: || Ok(String::new()) };
	/// let args = ["--stdin"].map(String::from);
	/// let failure = parse_args(&args, pipe).unwrap_err();
	/// assert_eq!(failure.error, ParseError::EmptyStdin);
	/// ```
	EmptyStdin,

	/// The stdin flag appeared in block position, where only `--next-stdin` may fill from the pipe
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinProvider, parse_args};
	/// # let terminal = StdinProvider { interactive: true, read: || panic!("this example never reads stdin") };
	/// let args = ["hello", "--next", "world", "--stdin"].map(String::from);
	/// let failure = parse_args(&args, terminal).unwrap_err();
	/// assert_eq!(failure.error, ParseError::StdinInsideBlock);
	/// ```
	StdinInsideBlock,

	/// Reading the piped text failed; carries the I/O error that stopped it
	///
	/// ```
	/// # use cfonts::cli::{ParseError, StdinError, StdinProvider, parse_args};
	/// let broken = StdinProvider { interactive: false, read: || Err(std::io::ErrorKind::BrokenPipe.into()) };
	/// let failure = parse_args(&[], broken).unwrap_err();
	/// assert_eq!(failure.error, ParseError::StdinUnreadable(StdinError(std::io::ErrorKind::BrokenPipe.into())));
	/// ```
	StdinUnreadable(StdinError),
}

impl ParseError<'_> {
	pub(crate) fn error_type(&self) -> ErrorType {
		match self {
			Self::NoTextSupplied => ErrorType::Error,
			Self::TextAlreadySupplied(_) => ErrorType::Error,
			Self::UnknownFlag(_) => ErrorType::Warning,
			Self::UnknownShortFlag(_) => ErrorType::Warning,
			Self::DelimiterIgnored => ErrorType::Warning,
			Self::MissingValue(_) => ErrorType::Error,
			Self::InvalidValue { .. } => ErrorType::Error,
			Self::ValueTooLarge { .. } => ErrorType::Error,
			Self::MidClusterArgumentRequired(_) => ErrorType::Error,
			Self::EmptyColorSegment { .. } => ErrorType::Error,
			Self::MixedColorDelimiters { .. } => ErrorType::Error,
			Self::TwoStopCount { .. } => ErrorType::Error,
			Self::PresetNotAlone { .. } => ErrorType::Error,
			Self::BackgroundList(_) => ErrorType::Error,
			Self::IndependentGradientIgnored => ErrorType::Warning,
			Self::GradientFlagMoved(_) => ErrorType::Error,
			Self::EmptyStdin => ErrorType::Error,
			Self::StdinInsideBlock => ErrorType::Error,
			Self::StdinUnreadable(_) => ErrorType::Error,
		}
	}

	/// The exit status the binary ends with when this problem aborts the parse
	///
	/// A stdin that could not be read is an I/O failure, `EX_IOERR`,
	/// every other problem is a command line that could not be used, `EX_USAGE`
	///
	/// ```
	/// use std::process::ExitCode;
	/// use cfonts::cli::{ParseError, StdinError};
	///
	/// assert_eq!(ParseError::NoTextSupplied.exit_code(), ExitCode::from(64));
	///
	/// let unreadable = ParseError::StdinUnreadable(StdinError(std::io::ErrorKind::BrokenPipe.into()));
	/// assert_eq!(unreadable.exit_code(), ExitCode::from(74));
	/// ```
	pub fn exit_code(&self) -> ExitCode {
		match self {
			Self::StdinUnreadable(_) => Process::io_error(),
			Self::NoTextSupplied
			| Self::TextAlreadySupplied(_)
			| Self::UnknownFlag(_)
			| Self::UnknownShortFlag(_)
			| Self::DelimiterIgnored
			| Self::MissingValue(_)
			| Self::InvalidValue { .. }
			| Self::ValueTooLarge { .. }
			| Self::MidClusterArgumentRequired(_)
			| Self::EmptyColorSegment { .. }
			| Self::MixedColorDelimiters { .. }
			| Self::TwoStopCount { .. }
			| Self::PresetNotAlone { .. }
			| Self::BackgroundList(_)
			| Self::IndependentGradientIgnored
			| Self::GradientFlagMoved(_)
			| Self::EmptyStdin
			| Self::StdinInsideBlock => Process::usage_error(),
		}
	}

	fn write_message(&self, f: &mut impl fmt::Write, color_enabled: bool) -> fmt::Result {
		let open = if color_enabled { Value::Yellow.ansi16_sgr().unwrap_or("") } else { "" };
		let close = if color_enabled { ANSI_RESET } else { "" };
		let prompt = if color_enabled { PROMPT_COLORED } else { PROMPT_PLAIN };
		let warning_open = if color_enabled { "\x1B[43m\x1B[30m" } else { "" };
		let error_open = if color_enabled { "\x1B[41m\x1B[37m" } else { "" };
		let reset = if color_enabled { "\x1B[0m" } else { "" };
		let flag = match self.error_type() {
			ErrorType::Warning => format!("{warning_open} WARNING {reset}"),
			ErrorType::Error => format!("{error_open} ERROR {reset}"),
		};

		match self {
			Self::NoTextSupplied => {
				write!(
					f,
					"{flag} You have to give cfonts something to style\nNo text was supplied by either pipe or argument\n\n{prompt} cfonts Hello"
				)
			}
			Self::TextAlreadySupplied(text) => {
				write!(
					f,
					"{flag} Text was already supplied, so \"{open}{text}{close}\" can't be added\nUse --next for another text block, or --next-stdin to fill one from a pipe\n\n{}\n\n{}",
					Args::Next.help(color_enabled),
					Args::NextStdin.help(color_enabled)
				)
			}
			Self::UnknownFlag(unknown_flag) => {
				write!(f, "{flag} An unknown flag \"{open}{unknown_flag}{close}\" was used and ignored")
			}
			Self::UnknownShortFlag(unknown_flag) => {
				write!(f, "{flag} An unknown flag \"{open}-{unknown_flag}{close}\" was used and ignored")
			}
			Self::DelimiterIgnored => {
				write!(
					f,
					"{flag} The end-of-options marker \"{open}--{close}\" does nothing here and was ignored\ncfonts reads text by position, so dashed text needs no delimiter\n{prompt} cfonts \"\" --next \"-v\""
				)
			}
			Self::MissingValue(args) => {
				write!(
					f,
					"{flag} The option \"{open}{args}{close}\" was supplied but no value was given\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::InvalidValue { argument: args, value, source } => {
				write!(f, "{flag} The option \"{open}{args}{close}\" was given an invalid value \"{open}{value}{close}\"")?;

				if let Some(source) = source {
					write!(f, "\nCause: {source}")?;
				}

				write!(f, "\n\n{}", args.help(color_enabled))
			}
			Self::ValueTooLarge { argument: args, value } => {
				write!(
					f,
					"{flag} The option \"{open}{args}{close}\" was given a value that is too large\n\"{open}{value}{close}\" is above its limit of {open}{}{close}\n\n{}",
					u16::MAX,
					args.help(color_enabled)
				)
			}
			Self::MidClusterArgumentRequired(args) => {
				write!(
					f,
					"{flag} The option \"{open}{args}{close}\" was supplied in a cluster without a value\nTo keep it in a cluster, make sure you add it to the end of it\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::EmptyColorSegment { argument: args, value } => {
				write!(
					f,
					"{flag} The option \"{open}{args}{close}\" has an empty segment in \"{open}{value}{close}\"\nEvery comma, dash or colon needs a color on both sides\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::MixedColorDelimiters { argument: args, value } => {
				write!(
					f,
					"{flag} The option \"{open}{args}{close}\" mixes delimiters in \"{open}{value}{close}\"\nUse commas for a list, a dash for a gradient or colons for a transition\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::TwoStopCount { argument: args, value, count } => {
				write!(
					f,
					"{flag} A gradient holds exactly two colors, \"{open}{value}{close}\" holds {open}{count}{close}\nJoin more colors with colons for a transition\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::PresetNotAlone { argument: args, value, preset } => {
				write!(
					f,
					"{flag} The preset \"{open}{preset}{close}\" stands alone, it cannot join \"{open}{value}{close}\"\n\n{}",
					args.help(color_enabled)
				)
			}
			Self::BackgroundList(value) => {
				write!(
					f,
					"{flag} A background takes one color, a gradient or a preset, not \"{open}{value}{close}\"\n\n{}",
					Args::Background.help(color_enabled)
				)
			}
			Self::IndependentGradientIgnored => {
				write!(
					f,
					"{flag} \"{open}independent-gradient{close}\" was ignored because no gradient was specified\n\n{}\n\n{}",
					Args::Color.help(color_enabled),
					Args::IndependentGradient.help(color_enabled)
				)
			}
			Self::GradientFlagMoved(spelling) => {
				let dashes = if spelling.chars().count() == 1 { "-" } else { "--" };
				write!(
					f,
					"{flag} The flag \"{open}{dashes}{spelling}{close}\" does not exist\nA gradient is colors joined by a dash, a transition by colons\n{prompt} cfonts Hello --colors red-blue\n{prompt} cfonts Hello --colors red:blue:green\n\n{}",
					Args::Color.help(color_enabled)
				)
			}
			Self::EmptyStdin => {
				write!(f, "{flag} Text from stdin was expected but stdin was empty,\ncheck the command you are piping from")
			}
			Self::StdinInsideBlock => {
				write!(
					f,
					"{flag} The stdin flag can't be used inside blocks,\nuse the --next-stdin flag instead\n\n{}\n\n{}",
					Args::Stdin.help(color_enabled),
					Args::NextStdin.help(color_enabled)
				)
			}
			Self::StdinUnreadable(stdin_error) => {
				if stdin_error.0.kind() == io::ErrorKind::InvalidData {
					write!(f, "{flag} The text piped to cfonts is not valid UTF-8,\ncfonts can only style unicode text")
				} else {
					write!(
						f,
						"{flag} Reading the text piped to cfonts failed ({open}{}{close}),\ncheck the command you are piping from",
						stdin_error.0
					)
				}
			}
		}
	}
}

impl Display for ParseError<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		self.write_message(f, Args::stderr_color_enabled())
	}
}

impl Error for ParseError<'_> {
	fn source(&self) -> Option<&(dyn Error + 'static)> {
		match self {
			Self::InvalidValue { source: Some(source), .. } => Some(source),
			Self::StdinUnreadable(stdin_error) => Some(&stdin_error.0),
			_ => None,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::cli::cli_parser::helpers;

	/// One exemplar per variant; the match below breaks compilation when the enum grows
	fn samples() -> Vec<ParseError<'static>> {
		let samples = vec![
			ParseError::NoTextSupplied,
			ParseError::TextAlreadySupplied("world"),
			ParseError::UnknownFlag("--unknown"),
			ParseError::UnknownShortFlag('u'),
			ParseError::DelimiterIgnored,
			ParseError::MissingValue(Args::Font),
			ParseError::InvalidValue { argument: Args::Color, value: "nope", source: None },
			ParseError::InvalidValue { argument: Args::Color, value: "#zz", source: Some(ColorError::HexCharacter) },
			ParseError::ValueTooLarge { argument: Args::LetterSpacing, value: "65536" },
			ParseError::MidClusterArgumentRequired(Args::Font),
			ParseError::EmptyColorSegment { argument: Args::Color, value: "red-" },
			ParseError::MixedColorDelimiters { argument: Args::Color, value: "red,blue-green" },
			ParseError::TwoStopCount { argument: Args::Color, value: "red-blue-green", count: 3 },
			ParseError::PresetNotAlone { argument: Args::Color, value: "pride,red", preset: "pride" },
			ParseError::BackgroundList("red,blue"),
			ParseError::IndependentGradientIgnored,
			ParseError::GradientFlagMoved("g"),
			ParseError::GradientFlagMoved("transition-gradient"),
			ParseError::EmptyStdin,
			ParseError::StdinInsideBlock,
			ParseError::StdinUnreadable(StdinError(io::ErrorKind::BrokenPipe.into())),
			ParseError::StdinUnreadable(StdinError(io::ErrorKind::InvalidData.into())),
		];

		// adding a ParseError variant makes this match non-exhaustive,
		// forcing the sample list above to learn about it
		for sample in &samples {
			match sample {
				ParseError::NoTextSupplied
				| ParseError::TextAlreadySupplied(_)
				| ParseError::UnknownFlag(_)
				| ParseError::UnknownShortFlag(_)
				| ParseError::DelimiterIgnored
				| ParseError::MissingValue(_)
				| ParseError::InvalidValue { .. }
				| ParseError::ValueTooLarge { .. }
				| ParseError::MidClusterArgumentRequired(_)
				| ParseError::EmptyColorSegment { .. }
				| ParseError::MixedColorDelimiters { .. }
				| ParseError::TwoStopCount { .. }
				| ParseError::PresetNotAlone { .. }
				| ParseError::BackgroundList(_)
				| ParseError::IndependentGradientIgnored
				| ParseError::GradientFlagMoved(_)
				| ParseError::EmptyStdin
				| ParseError::StdinInsideBlock
				| ParseError::StdinUnreadable(_) => {}
			}
		}

		samples
	}

	#[test]
	fn every_arm_renders_with_its_severity_label() {
		for error in samples() {
			let mut message = String::new();
			error.write_message(&mut message, false).unwrap();

			let expected = match error.error_type() {
				ErrorType::Warning => " WARNING ",
				ErrorType::Error => " ERROR ",
			};
			assert!(message.starts_with(expected), "{error:?} renders {message:?}");
			assert!(!message.contains('\x1B'), "{error:?} plain message contains escape codes");
		}
	}

	#[test]
	fn no_message_line_exceeds_eighty_columns() {
		for error in samples() {
			let mut message = String::new();
			error.write_message(&mut message, false).unwrap();

			for line in message.lines() {
				assert!(line.chars().count() <= 80, "{error:?} renders a {} column line: {line:?}", line.chars().count());
			}
		}
	}

	#[test]
	fn styled_and_plain_messages_differ_only_by_styling() {
		for error in samples() {
			let mut plain = String::new();
			let mut styled = String::new();
			error.write_message(&mut plain, false).unwrap();
			error.write_message(&mut styled, true).unwrap();

			assert_eq!(helpers::strip_styling(&styled), plain, "{error:?} variants differ beyond styling");
		}
	}

	#[test]
	fn text_already_supplied_is_error_typed() {
		assert_eq!(ParseError::TextAlreadySupplied("world").error_type(), ErrorType::Error);
	}

	#[test]
	fn stdin_errors_compare_by_kind() {
		// the OS detail is display-only; tests and consumers match on the kind
		let os_flavored = StdinError(io::Error::new(io::ErrorKind::BrokenPipe, "custom detail"));
		let bare = StdinError(io::ErrorKind::BrokenPipe.into());

		assert_eq!(os_flavored, bare);
		assert_ne!(bare, StdinError(io::ErrorKind::InvalidData.into()));
	}
}
