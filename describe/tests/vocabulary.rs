//! The vocabulary a library states its rules in: what each constructor builds, and how it is spelled.

use serde_json::json;
use terrace_describe::{Condition, Refinement, Reload};

/// Two constructors differing only in a variant are easy to swap, and a swap inverts a rule.
#[test]
fn every_condition_constructor_builds_its_own_variant() {
    let a = || "a".to_owned();
    assert_eq!(Condition::present("a"), Condition::Present(a()));
    assert_eq!(Condition::absent("a"), Condition::Absent(a()));
    assert_eq!(Condition::non_empty("a"), Condition::NonEmpty(a()));
    assert_eq!(Condition::empty("a"), Condition::Empty(a()));
    assert_eq!(
        Condition::equals("a", "x"),
        Condition::Equals(a(), json!("x"))
    );
    assert_eq!(
        Condition::not_equals("a", 1),
        Condition::NotEquals(a(), json!(1))
    );
    assert_eq!(Condition::above("a", 1), Condition::Above(a(), 1.into()));
    assert_eq!(
        Condition::matches("a", "^b$"),
        Condition::Matches(a(), "^b$".to_owned())
    );

    let (one, two) = (Condition::present("a"), Condition::absent("b"));
    assert_eq!(
        Condition::all([one.clone(), two.clone()]),
        Condition::All(vec![one.clone(), two.clone()])
    );
    assert_eq!(
        Condition::exactly_one([one.clone(), two.clone()]),
        Condition::ExactlyOne(vec![one.clone(), two.clone()])
    );
    assert_eq!(
        Condition::when(one.clone(), two.clone()),
        Condition::When(Box::new(one), Box::new(two))
    );
}

#[test]
fn every_refinement_constructor_builds_its_own_variant() {
    assert_eq!(
        Refinement::required_entries(["b", "a", "b"]),
        Refinement::RequiredEntries(["a".to_owned(), "b".to_owned()].into())
    );
    assert_eq!(
        Refinement::entry_names("^a$"),
        Refinement::EntryNames("^a$".to_owned())
    );
    assert_eq!(
        Refinement::pattern("^a$"),
        Refinement::Pattern("^a$".to_owned())
    );
    assert_eq!(
        Refinement::non_blank(),
        Refinement::Pattern(Refinement::NON_BLANK.to_owned())
    );
    let condition = Condition::present("a");
    assert_eq!(
        Refinement::holds(condition.clone()),
        Refinement::Holds(condition)
    );
}

/// The negated class lists exactly the characters `str::trim` removes. One more and the contract
/// refuses text the check accepts; one fewer and it accepts blank text.
#[test]
fn non_blank_excludes_exactly_unicode_white_space() {
    let body = Refinement::NON_BLANK
        .strip_prefix("[^")
        .and_then(|rest| rest.strip_suffix(']'))
        .expect("a negated class");

    let mut excluded: Vec<char> = Vec::new();
    let mut range_from = None;
    let mut rest = body.chars();
    while let Some(next) = rest.next() {
        let read = match next {
            '\\' => match rest.next().expect("an escape") {
                't' => '\t',
                'n' => '\n',
                'f' => '\x0c',
                'r' => '\r',
                'u' => {
                    let hex: String = rest.by_ref().take(4).collect();
                    u32::from_str_radix(&hex, 16)
                        .ok()
                        .and_then(char::from_u32)
                        .expect("a scalar value")
                }
                other => panic!("unknown escape `{other}`"),
            },
            '-' => {
                range_from = excluded.last().copied();
                continue;
            }
            literal => literal,
        };
        match range_from.take() {
            Some(from) => excluded.extend((from..=read).skip(1)),
            None => excluded.push(read),
        }
    }

    let white_space: Vec<char> = ('\0'..=char::MAX).filter(|c| c.is_whitespace()).collect();
    assert_eq!(excluded, white_space);
}

#[test]
fn a_reload_class_is_spelled_the_same_in_the_document_and_the_label() {
    for (class, spelling, live) in [
        (Reload::Live, "live", true),
        (Reload::Restart, "restart", false),
    ] {
        assert_eq!(class.label(), spelling);
        assert_eq!(serde_json::to_value(class).expect("a value"), spelling);
        assert_eq!(class.is_live(), live);
    }
}

/// A document written by a later version still reads, and an unknown class is never taken for
/// `live`: that would apply a change its author said needs a restart.
#[test]
fn an_unknown_reload_class_degrades() {
    let read: Reload = serde_json::from_value(json!("drain")).expect("a class");
    assert_eq!(read, Reload::Other);
    assert!(!read.is_live());
    assert_eq!(read.label(), "other");
}
