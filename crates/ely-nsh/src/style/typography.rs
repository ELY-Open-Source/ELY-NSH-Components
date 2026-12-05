//! The type roles: small uppercase labels, bold dark titles, light body text and monospace values.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{
    FONT_MONO, FONT_SANS, LABEL_TRACKING, LEADING_BODY, LEADING_LABEL, LEADING_TITLE, TEXT_BODY,
    TEXT_LABEL, TEXT_TITLE, WEIGHT_BODY, WEIGHT_LABEL, WEIGHT_TITLE, WEIGHT_VALUE,
};

/// A control's name: small, uppercase, tracked, dimmed.
pub fn label(content: impl IntoReactive<SharedString>) -> Text {
    text(content)
        .font_family(FONT_SANS.family)
        .uppercase()
        .text_size(TEXT_LABEL)
        .line_height(LEADING_LABEL)
        .letter_spacing(px(TEXT_LABEL.0 * LABEL_TRACKING))
        .font_weight(WEIGHT_LABEL)
        .text_color(move || theme().muted_foreground)
}

/// A heading: bold and in the full foreground.
pub fn title(content: impl IntoReactive<SharedString>) -> Text {
    text(content)
        .font_family(FONT_SANS.family)
        .text_size(TEXT_TITLE)
        .line_height(LEADING_TITLE)
        .font_weight(WEIGHT_TITLE)
        .text_color(move || theme().foreground)
}

/// Running text: light and dimmed under the titles.
pub fn body(content: impl IntoReactive<SharedString>) -> Text {
    text(content)
        .font_family(FONT_SANS.family)
        .text_size(TEXT_BODY)
        .line_height(LEADING_BODY)
        .font_weight(WEIGHT_BODY)
        .text_color(move || theme().muted_foreground)
}

/// A number: monospace with tabular figures, so columns of values line up.
pub fn value(content: impl IntoReactive<SharedString>) -> Text {
    text(content)
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .text_size(TEXT_BODY)
        .line_height(LEADING_BODY)
        .font_weight(WEIGHT_VALUE)
        .text_color(move || theme().foreground)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_are_the_shipped_families() {
        assert_eq!(FONT_SANS.family, "Geist");
        assert_eq!(FONT_MONO.family, "Geist Mono");
    }

    #[test]
    fn titles_outweigh_labels_and_labels_outweigh_body() {
        const { assert!(WEIGHT_TITLE.0 > WEIGHT_LABEL.0 && WEIGHT_LABEL.0 > WEIGHT_BODY.0) };
    }
}
