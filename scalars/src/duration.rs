//! Durations as configuration writes them: strings such as `15m`, `30s`, `1h 30m` or `90d`.
//!
//! [`parse`] reads one or more terms, each a whole number and a unit (`ns`, `us`, `ms`, `s`, `m`,
//! `h`, `d`), optionally separated by ASCII white space, and adds them up: `1h 30m` is ninety
//! minutes. A day is 86 400 seconds. There is no sign and no fraction. [`format()`] writes the
//! largest single unit that holds the value exactly (`90d`, `90s`, `1500ms`), which reads back to
//! the same value and is what terrace-config shows as an observed default.
//!
//! For `#[serde(with = "…")]` (feature `serde`): this module handles [`std::time::Duration`], and
//! the `time` submodule handles `time::Duration` (feature `time`).
//!
//! The grammar is a subset of the `humantime` crate's, written here rather than taken from it:
//! RUSTSEC-2026-0542 marks that crate unmaintained.
//!
//! A configured duration is never negative: the grammar has no sign, and serializing a negative
//! `time::Duration` fails rather than writing something that would not read back.

use core::fmt;
use core::time::Duration;
use terrace_describe::{Form, Scalar};

/// Why a string is not a duration.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DurationError {
    /// Nothing but white space.
    Empty,
    /// A term does not start with a digit, such as a sign or a fraction.
    ExpectedNumber(usize),
    /// A number has no unit after it.
    MissingUnit(usize),
    /// A unit this grammar does not know.
    UnknownUnit(String),
    /// The total does not fit a [`std::time::Duration`].
    Overflow,
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a duration cannot be empty"),
            Self::ExpectedNumber(at) => write!(f, "expected a whole number at byte {at}"),
            Self::MissingUnit(at) => write!(
                f,
                "the number at byte {at} has no unit; write `30s`, `15m`, `2h` or `90d`"
            ),
            Self::UnknownUnit(unit) => write!(
                f,
                "`{unit}` is not a unit; the units are `ns`, `us`, `ms`, `s`, `m`, `h` and `d`"
            ),
            Self::Overflow => f.write_str("the duration is too long"),
        }
    }
}

impl std::error::Error for DurationError {}

/// Nanoseconds in one of each unit the grammar accepts.
const UNITS: [(&str, u128); 7] = [
    ("d", 86_400_000_000_000),
    ("h", 3_600_000_000_000),
    ("m", 60_000_000_000),
    ("s", 1_000_000_000),
    ("ms", 1_000_000),
    ("us", 1_000),
    ("ns", 1),
];

/// Reads a duration such as `15m` or `1h 30m`.
///
/// # Errors
/// A [`DurationError`] naming the first thing that is not part of the grammar, or
/// [`DurationError::Overflow`] when the total exceeds [`Duration::MAX`].
pub fn parse(text: &str) -> Result<Duration, DurationError> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut total: u128 = 0;
    let mut terms = 0;
    loop {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        if at == bytes.len() {
            break;
        }
        let number_start = at;
        let mut number: u128 = 0;
        while let Some(digit) = bytes.get(at).filter(|b| b.is_ascii_digit()) {
            number = number
                .checked_mul(10)
                .and_then(|n| n.checked_add(u128::from(digit - b'0')))
                .ok_or(DurationError::Overflow)?;
            at += 1;
        }
        if at == number_start {
            return Err(DurationError::ExpectedNumber(at));
        }
        let unit_start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_alphabetic) {
            at += 1;
        }
        let unit = &text[unit_start..at];
        if unit.is_empty() {
            return Err(DurationError::MissingUnit(number_start));
        }
        let (_, nanos) = UNITS
            .iter()
            .find(|(name, _)| *name == unit)
            .ok_or_else(|| DurationError::UnknownUnit(unit.to_owned()))?;
        total = number
            .checked_mul(*nanos)
            .and_then(|term| total.checked_add(term))
            .ok_or(DurationError::Overflow)?;
        terms += 1;
    }
    if terms == 0 {
        return Err(DurationError::Empty);
    }
    let seconds = u64::try_from(total / 1_000_000_000).map_err(|_| DurationError::Overflow)?;
    let nanos = u32::try_from(total % 1_000_000_000).map_err(|_| DurationError::Overflow)?;
    Ok(Duration::new(seconds, nanos))
}

/// Writes `duration` in the largest unit that holds it exactly, which [`parse`] reads back to the
/// same value.
///
/// Not humantime's formatting, which writes ninety days as months and days (taking a month as
/// 30.44 days) and so documents a default nobody would type.
#[must_use]
pub fn format(duration: Duration) -> String {
    let nanos = duration.as_nanos();
    if nanos == 0 {
        return "0s".to_owned();
    }
    // `ns` divides everything, so the search always ends on a unit.
    let (unit, size) = UNITS
        .iter()
        .find(|(_, size)| nanos.is_multiple_of(*size))
        .unwrap_or(&("ns", 1));
    format!("{}{unit}", nanos / size)
}

/// Writes `duration` as [`format()`] does, for `#[serde(with = "terrace_scalars::duration")]`.
///
/// # Errors
/// Only those of `serializer`.
#[cfg(feature = "serde")]
pub fn serialize<S: serde::Serializer>(
    duration: &Duration,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format(*duration))
}

/// Reads a duration string, as [`parse`] does.
///
/// # Errors
/// If the value is not a string, or the string is not a duration.
#[cfg(feature = "serde")]
pub fn deserialize<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Duration, D::Error> {
    use serde::Deserialize as _;
    use serde::de::Error as _;
    // Borrowed where the format allows it, owned where it does not (an escaped JSON string, a
    // value from an environment layer).
    let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
    parse(&text).map_err(|error| D::Error::custom(format_args!("`{text}`: {error}")))
}

/// The same, for `time::Duration`: `#[serde(with = "terrace_scalars::duration::time")]`.
#[cfg(feature = "time")]
pub mod time {
    use super::{Duration, DurationError};
    use serde::de::Error as _;
    use serde::ser::Error as _;

    /// Writes `duration` as [`format()`](super::format()) does.
    ///
    /// # Errors
    /// If `duration` is negative.
    pub fn serialize<S: serde::Serializer>(
        duration: &::time::Duration,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let duration = Duration::try_from(*duration)
            .map_err(|_| S::Error::custom("a configured duration cannot be negative"))?;
        super::serialize(&duration, serializer)
    }

    /// Reads a duration string, as [`parse`](super::parse) does.
    ///
    /// # Errors
    /// If the string is not a duration, or names more seconds than `time::Duration` holds.
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<::time::Duration, D::Error> {
        let duration = super::deserialize(deserializer)?;
        ::time::Duration::try_from(duration).map_err(|_| D::Error::custom(DurationError::Overflow))
    }
}

/// The form of a duration written as [`parse`] reads it, for
/// `#[config(scalar_from = "terrace_scalars::DurationText")]`.
///
/// Its pattern accepts every string [`parse`] accepts, white space included; it also accepts a
/// total too long to hold, which only [`parse`] can refuse.
#[derive(Debug, Clone, Copy)]
pub struct DurationText;

impl Scalar for DurationText {
    const FORM: Form = Form::string("duration")
        .pattern(DURATION_PATTERN)
        .examples(&["30s", "15m", "1h 30m", "90d"]);
}

/// [`DurationText`]'s pattern: the grammar of [`parse`] in the portable subset terrace-config
/// enforces, so its white space is the ASCII white space [`u8::is_ascii_whitespace`] skips, spelled
/// out rather than `\s`.
const DURATION_PATTERN: &str = "^[\\t\\n\\f\\r ]*[0-9]+(ns|us|ms|s|m|h|d)([\\t\\n\\f\\r ]*[0-9]+(ns|us|ms|s|m|h|d))*[\\t\\n\\f\\r ]*$";

#[cfg(test)]
mod tests {
    use super::{DURATION_PATTERN, DurationError, format, parse};
    use core::time::Duration;
    #[cfg(feature = "time")]
    use serde::{Deserialize, Serialize};

    #[cfg(feature = "time")]
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Signed(#[serde(with = "super::time")] time::Duration);

    #[cfg(feature = "time")]
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Unsigned(#[serde(with = "super")] Duration);

    #[cfg(feature = "time")]
    fn read(text: &str) -> Result<time::Duration, serde_json::Error> {
        serde_json::from_str::<Signed>(&format!("\"{text}\"")).map(|Signed(d)| d)
    }

    #[test]
    fn formats_the_largest_exact_unit() {
        assert_eq!(format(Duration::ZERO), "0s");
        assert_eq!(format(Duration::from_hours(90 * 24)), "90d");
        assert_eq!(format(Duration::from_secs(90)), "90s");
        assert_eq!(format(Duration::from_secs(120)), "2m");
        assert_eq!(format(Duration::from_millis(1_500)), "1500ms");
        assert_eq!(format(Duration::from_nanos(7)), "7ns");
    }

    #[cfg(feature = "time")]
    #[test]
    fn parses_the_grammar() {
        assert_eq!(read("15m").unwrap(), time::Duration::minutes(15));
        assert_eq!(read("1h 30m").unwrap(), time::Duration::minutes(90));
        assert_eq!(read("90d").unwrap(), time::Duration::days(90));
        assert_eq!(read("250ms").unwrap(), time::Duration::milliseconds(250));
    }

    #[cfg(feature = "time")]
    #[test]
    fn refuses_what_is_not_a_duration() {
        for text in ["", "15", "-5m", "fifteen minutes", "5 parsecs"] {
            assert!(read(text).is_err(), "`{text}` was accepted");
        }
        assert!(
            serde_json::from_str::<Signed>("900").is_err(),
            "a bare number was accepted"
        );
    }

    #[cfg(feature = "time")]
    #[test]
    fn refuses_a_duration_longer_than_time_holds() {
        // `u64::MAX` seconds parse as a `std` duration and do not fit an `i64` of seconds.
        let text = format!("{}s", u64::MAX);
        assert!(read(&text).is_err());
    }

    #[cfg(feature = "time")]
    #[test]
    fn refuses_to_write_a_negative_duration() {
        assert!(serde_json::to_string(&Signed(time::Duration::seconds(-1))).is_err());
    }

    #[cfg(feature = "time")]
    #[test]
    fn round_trips() {
        for duration in [
            time::Duration::ZERO,
            time::Duration::seconds(30),
            time::Duration::minutes(15),
            time::Duration::days(90),
            time::Duration::milliseconds(1_500),
            time::Duration::nanoseconds(1),
        ] {
            let text = serde_json::to_string(&Signed(duration)).unwrap();
            assert_eq!(
                serde_json::from_str::<Signed>(&text).unwrap(),
                Signed(duration)
            );
        }
        let unsigned = Unsigned(Duration::from_secs(2));
        let text = serde_json::to_string(&unsigned).unwrap();
        assert_eq!(text, "\"2s\"");
        assert_eq!(serde_json::from_str::<Unsigned>(&text).unwrap(), unsigned);
    }

    #[test]
    fn parse_reports_the_first_problem() {
        assert_eq!(parse("  "), Err(DurationError::Empty));
        assert_eq!(parse("-5m"), Err(DurationError::ExpectedNumber(0)));
        assert_eq!(parse("1.5h"), Err(DurationError::MissingUnit(0)));
        assert_eq!(parse("15"), Err(DurationError::MissingUnit(0)));
        assert_eq!(parse("1h 15 m"), Err(DurationError::MissingUnit(3)));
        assert_eq!(parse("3w"), Err(DurationError::UnknownUnit("w".to_owned())));
        assert_eq!(parse("1H"), Err(DurationError::UnknownUnit("H".to_owned())));
        assert_eq!(
            parse(&format!("{}s", u128::MAX)),
            Err(DurationError::Overflow)
        );
        assert_eq!(
            parse(&format!("{}s 1s", u64::MAX)),
            Err(DurationError::Overflow)
        );
    }

    #[test]
    fn parse_adds_terms_and_ignores_surrounding_space() {
        assert_eq!(parse(" 1h30m "), Ok(Duration::from_mins(90)));
        assert_eq!(
            parse("1d 1h 1m 1s 1ms 1us 1ns"),
            Ok(Duration::new(90_061, 1_001_001))
        );
        assert_eq!(parse("0s"), Ok(Duration::ZERO));
        assert_eq!(
            parse(&format!("{}s", u64::MAX)),
            Ok(Duration::new(u64::MAX, 0))
        );
    }

    #[test]
    fn format_reads_back_through_parse() {
        let mut value: u64 = 1;
        for _ in 0..2_000 {
            // A cheap deterministic walk over magnitudes from nanoseconds to centuries.
            value = value
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let duration = Duration::from_nanos(value >> (value % 40));
            assert_eq!(parse(&format(duration)), Ok(duration), "{duration:?}");
        }
        assert_eq!(parse(&format(Duration::MAX)), Ok(Duration::MAX));
    }

    /// The published pattern never refuses what `parse` accepts, and accepts nothing more than a
    /// total too long to hold. Strings are drawn from the grammar's own alphabet plus a few that
    /// are not in it, so most are near misses.
    #[test]
    fn the_pattern_agrees_with_the_parser() {
        const PIECES: [&str; 22] = [
            "0",
            "1",
            "7",
            "15",
            "90",
            "18446744073709551616",
            "ns",
            "us",
            "ms",
            "s",
            "m",
            "h",
            "d",
            " ",
            "\t",
            "\n",
            "\r",
            "\u{c}",
            "\u{b}",
            "-",
            ".",
            "x",
        ];
        let pattern = regex::Regex::new(DURATION_PATTERN).expect("the pattern compiles");
        let mut state: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut accepted = 0;
        for _ in 0..50_000 {
            let len = usize::try_from(next() % 7).expect("small");
            let text: String = (0..len)
                .map(|_| PIECES[usize::try_from(next() % 22).expect("small")])
                .collect();
            let parsed = parse(&text);
            let matched = pattern.is_match(&text);
            match parsed {
                Ok(_) => {
                    accepted += 1;
                    assert!(matched, "the pattern refuses `{text:?}`, which parses");
                }
                Err(DurationError::Overflow) => {}
                Err(error) => assert!(!matched, "the pattern accepts `{text:?}`: {error}"),
            }
        }
        assert!(
            accepted > 1_000,
            "the sweep reached too few valid strings: {accepted}"
        );
    }
}
