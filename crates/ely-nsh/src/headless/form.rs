//! Forms with no look: the preset field sets, their checks, and the edits of row lists kept flat.

use nsh_core::prelude::SharedString;

use crate::copy;

/// What a preset field holds, which sets its check and keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Any text.
    Text,
    /// An e-mail address.
    Email,
    /// A new password.
    Password,
    /// The password again.
    Confirm,
    /// A card number: 12 to 19 digits passing the Luhn check.
    CardNumber,
    /// MM/YY with a month from 01 to 12.
    Expiry,
    /// Digits.
    Digits,
}

/// One preset field: its label, what it holds, and whether it may stay empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub label: &'static str,
    pub kind: Kind,
    pub required: bool,
}

const fn field(label: &'static str, kind: Kind, required: bool) -> Field {
    Field {
        label,
        kind,
        required,
    }
}

pub const ADDRESS: [Field; 6] = [
    field(copy::ADDRESS_LINE1, Kind::Text, true),
    field(copy::ADDRESS_LINE2, Kind::Text, false),
    field(copy::ADDRESS_CITY, Kind::Text, true),
    field(copy::ADDRESS_REGION, Kind::Text, false),
    field(copy::ADDRESS_POSTAL_CODE, Kind::Text, true),
    field(copy::ADDRESS_COUNTRY, Kind::Text, true),
];
pub const LOGIN: [Field; 2] = [
    field(copy::LOGIN_EMAIL, Kind::Email, true),
    field(copy::LOGIN_PASSWORD, Kind::Password, true),
];
pub const SIGNUP: [Field; 4] = [
    field(copy::SIGNUP_NAME, Kind::Text, true),
    field(copy::SIGNUP_EMAIL, Kind::Email, true),
    field(copy::SIGNUP_PASSWORD, Kind::Password, true),
    field(copy::SIGNUP_CONFIRM, Kind::Confirm, true),
];
pub const CARD: [Field; 4] = [
    field(copy::CARD_NUMBER, Kind::CardNumber, true),
    field(copy::CARD_NAME, Kind::Text, true),
    field(copy::CARD_EXPIRY, Kind::Expiry, true),
    field(copy::CARD_CVC, Kind::Digits, true),
];

/// The digit pattern of a field typed on the number pad, its separators inserted; it holds every length the field's check accepts. `None` for a text field.
pub fn pattern(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::CardNumber => Some("#### #### #### #### ###"),
        Kind::Expiry => Some("##/##"),
        Kind::Digits => Some("####"),
        Kind::Text | Kind::Email | Kind::Password | Kind::Confirm => None,
    }
}

/// The message for each field, empty where it passes; a confirm field matches the password before it.
pub fn check(fields: &[Field], values: &[SharedString]) -> Vec<&'static str> {
    let password = fields
        .iter()
        .zip(values)
        .find(|(f, _)| f.kind == Kind::Password)
        .map(|(_, v)| v.as_ref());
    fields
        .iter()
        .zip(values)
        .map(|(f, raw)| {
            let v = raw.trim();
            if v.is_empty() {
                return if f.required { copy::FORM_REQUIRED } else { "" };
            }
            match f.kind {
                Kind::Email if !email(v) => copy::FORM_INVALID_EMAIL,
                Kind::Confirm if Some(raw.as_ref()) != password => copy::SIGNUP_MISMATCH,
                Kind::CardNumber if !card(v) => copy::CARD_INVALID_NUMBER,
                Kind::Expiry if !expiry(v) => copy::CARD_INVALID_EXPIRY,
                Kind::Digits if !cvc(v) => copy::CARD_INVALID_CVC,
                _ => "",
            }
        })
        .collect()
}

fn email(v: &str) -> bool {
    let Some((local, domain)) = v.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && !v.contains(char::is_whitespace)
        && domain
            .split_once('.')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && !b.ends_with('.'))
}

fn card(v: &str) -> bool {
    let digits: Vec<u32> = v
        .chars()
        .filter(|c| *c != ' ')
        .map(|c| c.to_digit(10).unwrap_or(10))
        .collect();
    if !(12..=19).contains(&digits.len()) || digits.contains(&10) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| match (i % 2, d * 2) {
            (1, x) if x > 9 => x - 9,
            (1, x) => x,
            _ => *d,
        })
        .sum();
    sum.is_multiple_of(10)
}

fn expiry(v: &str) -> bool {
    let Some((m, y)) = v.split_once('/') else {
        return false;
    };
    let digits = |p: &str| p.len() == 2 && p.chars().all(|c| c.is_ascii_digit());
    digits(m) && digits(y) && m.parse::<u8>().is_ok_and(|m| (1..=12).contains(&m))
}

fn cvc(v: &str) -> bool {
    (3..=4).contains(&v.len()) && v.chars().all(|c| c.is_ascii_digit())
}

/// `rows` of `width` cells with `at` removed; an index past the end changes nothing.
pub fn remove_row(rows: &[SharedString], width: usize, at: usize) -> Vec<SharedString> {
    let mut next = rows.to_vec();
    if (at + 1) * width <= next.len() {
        next.drain(at * width..(at + 1) * width);
    }
    next
}

/// `rows` with one empty row of `width` cells added at the end.
pub fn add_row(rows: &[SharedString], width: usize) -> Vec<SharedString> {
    let mut next = rows.to_vec();
    next.extend((0..width).map(|_| SharedString::default()));
    next
}

/// `rows` with cell `cell` of row `at` set to `to`.
pub fn set_cell(
    rows: &[SharedString],
    width: usize,
    at: usize,
    cell: usize,
    to: SharedString,
) -> Vec<SharedString> {
    let mut next = rows.to_vec();
    if let Some(slot) = next.get_mut(at * width + cell) {
        *slot = to;
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&'static str]) -> Vec<SharedString> {
        v.iter().map(|x| SharedString::from(*x)).collect()
    }

    #[test]
    fn login_needs_both_fields_and_a_real_address() {
        assert_eq!(check(&LOGIN, &s(&["", ""])), [copy::FORM_REQUIRED; 2]);
        assert_eq!(
            check(&LOGIN, &s(&["a@b", "x"]))[0],
            copy::FORM_INVALID_EMAIL
        );
        assert_eq!(check(&LOGIN, &s(&["a@b.co", "x"])), ["", ""]);
        assert_eq!(
            check(&LOGIN, &s(&["a b@c.co", "x"]))[0],
            copy::FORM_INVALID_EMAIL
        );
    }

    #[test]
    fn signup_confirm_matches_the_password() {
        let v = s(&["Mara", "m@l.io", "secret", "secrets"]);
        assert_eq!(check(&SIGNUP, &v)[3], copy::SIGNUP_MISMATCH);
        let v = s(&["Mara", "m@l.io", "secret", "secret"]);
        assert!(check(&SIGNUP, &v).iter().all(|m| m.is_empty()));
        let v = s(&["Mara", "m@l.io", "secret ", "secret"]);
        assert_eq!(check(&SIGNUP, &v)[3], copy::SIGNUP_MISMATCH);
    }

    #[test]
    fn cards_pass_luhn_and_expiry_takes_mm_yy() {
        let ok = s(&["4242 4242 4242 4242", "M L", "09/29", "123"]);
        assert!(check(&CARD, &ok).iter().all(|m| m.is_empty()));
        let bad = s(&["4242 4242 4242 4241", "M L", "13/29", "12a"]);
        assert_eq!(
            check(&CARD, &bad),
            [
                copy::CARD_INVALID_NUMBER,
                "",
                copy::CARD_INVALID_EXPIRY,
                copy::CARD_INVALID_CVC
            ]
        );
        assert!(!expiry("+1/29"));
        assert!(!cvc("12") && !cvc("12345") && cvc("1234"));
        assert!(!card("4242-4242-4242-4242"));
        assert!(!card("4242"));
    }

    #[test]
    fn optional_address_lines_may_stay_empty() {
        let v = s(&["1 Main", "", "Oslo", "", "0150", "Norway"]);
        assert!(check(&ADDRESS, &v).iter().all(|m| m.is_empty()));
    }

    #[test]
    fn rows_add_remove_and_set_by_width() {
        let rows = s(&["a", "1", "b", "2"]);
        assert_eq!(remove_row(&rows, 2, 0), s(&["b", "2"]));
        assert_eq!(remove_row(&rows, 2, 2), rows);
        assert_eq!(add_row(&rows, 2), s(&["a", "1", "b", "2", "", ""]));
        assert_eq!(
            set_cell(&rows, 2, 1, 0, "c".into()),
            s(&["a", "1", "c", "2"])
        );
        assert_eq!(set_cell(&rows, 2, 5, 0, "c".into()), rows);
    }
}

#[cfg(test)]
mod pattern_tests {
    use super::*;
    use crate::headless::mask;

    /// `digits` followed by the Luhn check digit.
    fn luhn(digits: &str) -> String {
        for last in 0..10 {
            let candidate = format!("{digits}{last}");
            if card(&candidate) {
                return candidate;
            }
        }
        unreachable!("one check digit always passes")
    }

    #[test]
    fn every_accepted_length_keeps_all_its_digits_through_its_pattern() {
        let fields = [
            field("", Kind::CardNumber, true),
            field("", Kind::Expiry, true),
            field("", Kind::Digits, true),
        ];
        let mut accepted: Vec<(Kind, String)> = (11..=18)
            .map(|n| (Kind::CardNumber, luhn(&"4".repeat(n))))
            .collect();
        accepted.extend(["0128", "1299"].map(|d| (Kind::Expiry, d.to_owned())));
        accepted.extend(["123", "1234"].map(|d| (Kind::Digits, d.to_owned())));
        for (kind, digits) in accepted {
            let p = pattern(kind).expect("a digit field has a pattern");
            let shown = mask::format(p, &digits);
            assert_eq!(
                shown.chars().filter(char::is_ascii_digit).count(),
                digits.len(),
                "{kind:?} {digits}"
            );
            let at = fields.iter().position(|f| f.kind == kind).unwrap();
            let mut values = vec![SharedString::default(); fields.len()];
            values[at] = shown.clone().into();
            assert_eq!(
                check(&fields[at..=at], &values[at..=at]),
                [""],
                "{kind:?} {shown}"
            );
        }
    }
}
