//! Input masks: `#` takes a digit, anything else is a literal written as the digits reach it; the slot digits are the state.

/// The digit slot of a pattern.
pub const SLOT: char = '#';

/// `digits` laid into `pattern`: slots in order, a literal only before a following digit; extra digits are cut.
pub fn format(pattern: &str, digits: &str) -> String {
    let mut digits = digits.chars().filter(char::is_ascii_digit).peekable();
    let mut out = String::new();
    for p in pattern.chars() {
        if digits.peek().is_none() {
            break;
        }
        if p == SLOT {
            out.extend(digits.next());
        } else {
            out.push(p);
        }
    }
    out
}

/// How many digits the pattern takes.
pub fn slots(pattern: &str) -> usize {
    pattern.chars().filter(|c| *c == SLOT).count()
}

/// Every slot holds a digit.
pub fn complete(pattern: &str, digits: &str) -> bool {
    digits.len() == slots(pattern)
}

/// What the field shows while empty: the pattern with its slots as underscores.
pub fn hint(pattern: &str) -> String {
    pattern.replace(SLOT, "_")
}

/// The slot digits of a formatted `display`, read by position; a literal place holding another character is an error.
pub fn digits_of(pattern: &str, display: &str) -> Result<String, String> {
    let mut digits = String::new();
    let mut places = pattern.chars();
    for (at, c) in display.chars().enumerate() {
        match places.next() {
            Some(SLOT) if c.is_ascii_digit() => digits.push(c),
            Some(SLOT) => {
                return Err(format!(
                    "{display:?} holds {c:?} at slot {at} of {pattern:?}"
                ));
            }
            Some(literal) if literal == c => {}
            Some(literal) => {
                return Err(format!(
                    "{display:?} holds {c:?} where {pattern:?} has {literal:?}"
                ));
            }
            None => return Err(format!("{display:?} is longer than {pattern:?}")),
        }
    }
    Ok(digits)
}

/// The slot digits after the field's text went from `before` (the formatted value) to `after`.
/// An edit is the span between their common prefix and suffix: its removed slots go, its inserted digits are input at that slot.
/// Removing only literals also removes the digit before them. Text that replaces the whole field is read by position when it
/// fits the pattern from the start and holds a non-digit literal (`+1 234` autofilled) or fills it (its own value pasted back), else every digit in it is input.
pub fn edit(pattern: &str, before: &str, after: &str) -> Result<String, String> {
    let old: Vec<char> = before.chars().collect();
    let new: Vec<char> = after.chars().collect();
    let digits: Vec<char> = digits_of(pattern, before)?.chars().collect();
    let places: Vec<char> = pattern.chars().collect();
    let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let room = old.len().min(new.len()) - head;
    let tail = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let digits_in = |text: &[char]| {
        text.iter()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
    };
    if head == 0 && tail == 0 {
        let literal = new
            .iter()
            .zip(&places)
            .any(|(c, p)| *p != SLOT && !c.is_ascii_digit() && c == p);
        let fits = digits_of(pattern, after);
        let read = match fits {
            Ok(read) if literal || new.len() == places.len() => read,
            _ => digits_in(&new),
        };
        return Ok(read.chars().take(slots(pattern)).collect());
    }
    let slot_before = |at: usize| {
        places[..at.min(places.len())]
            .iter()
            .filter(|p| **p == SLOT)
            .count()
    };
    let (start, end) = (head, old.len() - tail);
    let mut first = slot_before(start);
    let mut removed = slot_before(end) - first;
    let inserted = digits_in(&new[head..new.len() - tail]);
    if removed == 0 && end > start && inserted.is_empty() && first > 0 {
        first -= 1;
        removed = 1;
    }
    let mut next: String = digits[..first].iter().collect();
    next.push_str(&inserted);
    next.extend(&digits[(first + removed).min(digits.len())..]);
    Ok(next.chars().take(slots(pattern)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATE: &str = "##/##/####";

    #[test]
    fn a_full_formatted_value_pasted_back_round_trips() {
        assert_eq!(edit("##1#", "", "1213").unwrap(), "123");
        assert_eq!(format("##1#", &edit("##1#", "", "121").unwrap()), "1211");
    }

    #[test]
    fn digits_fill_slots_and_literals_wait_for_a_digit() {
        assert_eq!(format(DATE, "123"), "12/3");
        assert_eq!(format(DATE, "12311999"), "12/31/1999");
        assert_eq!(format(DATE, "123119991"), "12/31/1999");
        assert_eq!(hint(DATE), "__/__/____");
    }

    #[test]
    fn the_reviewed_cases() {
        assert_eq!(edit("+1 ###", "", "2").unwrap(), "2");
        assert_eq!(edit("+1 ###", "+1 2", "+1 23").unwrap(), "23");
        assert_eq!(edit("##1#", "", "121").unwrap(), "121");
        assert_eq!(format("##1#", "121"), "1211");
        assert_eq!(edit("1###", "", "123").unwrap(), "123");
        assert_eq!(edit("+1 ###", "", "+1 234").unwrap(), "234");
        assert_eq!(edit(DATE, "12/3", "123").unwrap(), "13");
        assert!(digits_of("+1 ###", "+2 3").is_err());
    }

    /// Every pattern up to five places over `#`, `1`, `/`.
    fn patterns() -> Vec<String> {
        let mut all = vec![String::new()];
        let mut out = Vec::new();
        for _ in 0..5 {
            all = all
                .iter()
                .flat_map(|p| ['#', '1', '/'].map(|c| format!("{p}{c}")))
                .collect();
            out.extend(all.iter().filter(|p| p.contains(SLOT)).cloned());
        }
        out
    }

    /// Every digit string over `1`, `2` up to `n` long.
    fn strings(n: usize) -> Vec<String> {
        let mut all = vec![String::new()];
        let mut out = vec![String::new()];
        for _ in 0..n {
            all = all
                .iter()
                .flat_map(|d| ['1', '2'].map(|c| format!("{d}{c}")))
                .collect();
            out.extend(all.iter().cloned());
        }
        out
    }

    #[test]
    fn every_display_reads_back_its_digits() {
        for pattern in patterns() {
            for d in strings(slots(&pattern)) {
                assert_eq!(
                    digits_of(&pattern, &format(&pattern, &d)).unwrap(),
                    d,
                    "{pattern} {d}"
                );
            }
        }
    }

    #[test]
    fn every_single_edit_lands_on_its_slot() {
        for pattern in patterns() {
            let places: Vec<char> = pattern.chars().collect();
            let slot_before = |at: usize| places[..at].iter().filter(|p| **p == SLOT).count();
            for d in strings(slots(&pattern)) {
                let shown: Vec<char> = format(&pattern, &d).chars().collect();
                let digits: Vec<char> = d.chars().collect();
                let mut expected: Vec<(String, String)> = Vec::new();
                for at in 0..=shown.len() {
                    for c in ['1', '2'] {
                        let mut text = shown.clone();
                        text.insert(at, c);
                        let mut next = digits.clone();
                        next.insert(slot_before(at), c);
                        next.truncate(slots(&pattern));
                        expected.push((text.iter().collect(), next.iter().collect()));
                    }
                }
                for (at, place) in places.iter().enumerate().take(shown.len()) {
                    let mut text = shown.clone();
                    text.remove(at);
                    let mut next = digits.clone();
                    let k = if *place == SLOT {
                        Some(slot_before(at))
                    } else {
                        slot_before(at).checked_sub(1)
                    };
                    if let Some(k) = k {
                        next.remove(k);
                    }
                    expected.push((text.iter().collect(), next.iter().collect()));
                }
                let before: String = shown.iter().collect();
                for (text, _) in &expected {
                    let got = edit(&pattern, &before, text).unwrap();
                    let allowed: Vec<&String> = expected
                        .iter()
                        .filter(|(t, _)| t == text)
                        .map(|(_, n)| n)
                        .collect();
                    assert!(
                        allowed.contains(&&got),
                        "{pattern:?}: {before:?} -> {text:?} gave {got:?}, allowed {allowed:?}"
                    );
                }
            }
        }
    }
}
