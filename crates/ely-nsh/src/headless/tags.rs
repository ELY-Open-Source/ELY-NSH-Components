//! Tag lists: a draft becomes a tag on Return or a comma; Backspace in an empty draft takes the last tag back.

use nsh_core::prelude::SharedString;

/// The tags with `draft` added: trimmed, not empty, not already there.
pub fn add(tags: &[SharedString], draft: &str) -> Option<Vec<SharedString>> {
    let tag = draft.trim().trim_end_matches(',').trim();
    if tag.is_empty() || tags.iter().any(|t| t.as_ref() == tag) {
        return None;
    }
    let mut next = tags.to_vec();
    next.push(tag.to_owned().into());
    Some(next)
}

/// The tags without the one at `index`.
pub fn remove(tags: &[SharedString], index: usize) -> Vec<SharedString> {
    let mut next = tags.to_vec();
    if index < next.len() {
        next.remove(index);
    }
    next
}

/// The draft ends in a comma: the tag before it is done.
pub fn ends_tag(draft: &str) -> bool {
    draft.ends_with(',')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(list: &[&str]) -> Vec<SharedString> {
        list.iter()
            .map(|t| SharedString::from(t.to_string()))
            .collect()
    }

    #[test]
    fn a_draft_adds_once_trimmed() {
        assert_eq!(
            add(&tags(&["bass"]), " drums, "),
            Some(tags(&["bass", "drums"]))
        );
        assert_eq!(add(&tags(&["bass"]), "bass"), None);
        assert_eq!(add(&tags(&[]), "  ,"), None);
    }

    #[test]
    fn removing_keeps_the_order() {
        assert_eq!(remove(&tags(&["a", "b", "c"]), 1), tags(&["a", "c"]));
        assert_eq!(remove(&tags(&["a"]), 3), tags(&["a"]));
        assert!(ends_tag("synth,") && !ends_tag("synth"));
    }
}
