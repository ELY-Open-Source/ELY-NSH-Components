//! Text: running text in a type role; Heading, Label, Caption, Truncate and Blockquote are its aliases.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{
    FONT_SANS, LABEL_TRACKING, LEADING_BODY, LEADING_CAPTION, LEADING_DISPLAY, LEADING_HEADING,
    LEADING_LABEL, LEADING_TITLE, LINE, Size, TEXT_BODY, TEXT_CAPTION, TEXT_DISPLAY, TEXT_HEADING,
    TEXT_LABEL, TEXT_TITLE, WEIGHT_BODY, WEIGHT_LABEL, WEIGHT_TITLE,
};
use crate::alias;

/// The type role of a [`Text`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextVariant {
    /// Running text: light and dimmed.
    #[default]
    Body,
    /// A heading: bold, in the full foreground, a header for screen readers (Heading).
    Heading,
    /// A small uppercase name (Label).
    Label,
    /// A small note under a value (Caption).
    Caption,
    /// Body text held to one line, cut with an ellipsis (Truncate).
    Truncate,
    /// A quotation set off by a 1px rule in the foreground (Blockquote).
    Quote,
}

/// The props of [`Text`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextProps {
    /// The words.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The type role.
    #[prop(default)]
    pub variant: Prop<TextVariant>,
    /// Small, default or large within the role.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Type size, leading and weight of a role at a size; all on the 4pt grid.
fn metrics(variant: TextVariant, size: Size) -> (Points, Points, FontWeight) {
    match (variant, size) {
        (TextVariant::Heading, Size::Small) => (TEXT_TITLE, LEADING_TITLE, WEIGHT_TITLE),
        (TextVariant::Heading, Size::Default) => (TEXT_HEADING, LEADING_HEADING, WEIGHT_TITLE),
        (TextVariant::Heading, Size::Large) => (TEXT_DISPLAY, LEADING_DISPLAY, WEIGHT_TITLE),
        (TextVariant::Label, Size::Large) => (TEXT_CAPTION, LEADING_CAPTION, WEIGHT_LABEL),
        (TextVariant::Label, _) => (TEXT_LABEL, LEADING_LABEL, WEIGHT_LABEL),
        (TextVariant::Caption, Size::Large) => (TEXT_BODY, LEADING_BODY, WEIGHT_BODY),
        (TextVariant::Caption, _) => (TEXT_CAPTION, LEADING_CAPTION, WEIGHT_BODY),
        (TextVariant::Quote, Size::Small) => (TEXT_BODY, LEADING_BODY, WEIGHT_BODY),
        (TextVariant::Quote, _) => (TEXT_TITLE, LEADING_TITLE, WEIGHT_BODY),
        (_, Size::Small) => (TEXT_CAPTION, LEADING_CAPTION, WEIGHT_BODY),
        (_, Size::Default) => (TEXT_BODY, LEADING_BODY, WEIGHT_BODY),
        (_, Size::Large) => (TEXT_TITLE, LEADING_TITLE, WEIGHT_BODY),
    }
}

/// One text node; the role sets size, weight, case and tone, a heading also its role for screen readers; a new role rebuilds the node.
#[component]
pub fn Text(props: TextProps) -> impl IntoElement {
    let (text, size) = (props.text, props.size);
    dynamic(move || {
        let variant = props.variant.get();
        untracked(move || words(text, size, variant))
    })
}

/// The node of one role; size and words follow their props in place.
fn words(text: Prop<SharedString>, size: Prop<Size>, variant: TextVariant) -> AnyElement {
    let metric = move || metrics(variant, size.get());
    let words = nsh_core::prelude::text(text)
        .font_family(FONT_SANS.family)
        .text_size(move || metric().0)
        .line_height(move || metric().1)
        .font_weight(metric().2)
        .letter_spacing(move || {
            px(if variant == TextVariant::Label {
                metric().0.0 * LABEL_TRACKING
            } else {
                0.0
            })
        })
        .text_color(move || {
            if variant == TextVariant::Heading {
                theme().foreground
            } else {
                theme().muted_foreground
            }
        });
    match variant {
        TextVariant::Heading => words.role(AccessibilityRole::Header).into_element(),
        TextVariant::Label => words.uppercase().into_element(),
        TextVariant::Truncate => words.truncate().into_element(),
        TextVariant::Quote => view()
            .border_l(LINE)
            .border_color(move || theme().foreground)
            .pl(px(24.0))
            .py(px(4.0))
            .child(words)
            .into_element(),
        TextVariant::Body | TextVariant::Caption => words.into_element(),
    }
}

alias!(
    Text,
    TextVariant::Heading,
    #[doc = "A heading: bold, dark, a header for screen readers."]
    Heading
);
alias!(
    Text,
    TextVariant::Label,
    #[doc = "A small uppercase name."]
    Label
);
alias!(
    Text,
    TextVariant::Caption,
    #[doc = "A small note under a value."]
    Caption
);
alias!(
    Text,
    TextVariant::Truncate,
    #[doc = "Body text held to one line and cut with an ellipsis; screen readers read it whole."]
    Truncate
);
alias!(
    Text,
    TextVariant::Quote,
    #[doc = "A quotation set off by a 1px rule."]
    Blockquote
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_sits_on_the_grid_and_headings_outweigh_body() {
        for v in [
            TextVariant::Body,
            TextVariant::Heading,
            TextVariant::Label,
            TextVariant::Caption,
            TextVariant::Truncate,
            TextVariant::Quote,
        ] {
            for s in [Size::Small, Size::Default, Size::Large] {
                let (_, leading, _) = metrics(v, s);
                assert_eq!(leading.0 % 4.0, 0.0);
            }
        }
        assert!(
            metrics(TextVariant::Heading, Size::Small).2.0
                > metrics(TextVariant::Body, Size::Small).2.0
        );
    }
}
