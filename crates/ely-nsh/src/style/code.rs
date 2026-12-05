//! Code: a monospace token in running text; Kbd is its key-cap alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{FONT_MONO, LINE, RADIUS, Size, WEIGHT_VALUE};
use crate::alias;

/// The look of a [`Code`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeVariant {
    /// On a muted ground.
    #[default]
    Default,
    /// Each key a hairline cap with a 2pt base (Kbd).
    Kbd,
}

/// The props of [`Code`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeProps {
    /// The token; Kbd splits it at ` + ` into keys.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Text size and the cap's height.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (12.0, 20.0),
        Size::Default => (13.0, 24.0),
        Size::Large => (14.0, 28.0),
    }
}

/// The keys of a combination: `Ctrl + S` is `Ctrl`, `S`.
fn keys(combo: &str) -> Vec<SharedString> {
    combo
        .split(" + ")
        .filter(|k| !k.is_empty())
        .map(|k| SharedString::from(k.to_owned()))
        .collect()
}

/// Monospace text in the full foreground.
fn mono(content: impl IntoReactive<SharedString>, size: impl Fn() -> f32 + 'static) -> Text {
    text(content)
        .font_family(FONT_MONO.family)
        .font_weight(WEIGHT_VALUE)
        .text_size(move || px(size()))
        .text_color(move || theme().foreground)
}

/// Inline code reads as its text; a key combination is a row of caps that screen readers read as one text.
#[component]
pub fn Code(props: CodeProps) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    if props.variant.get_untracked() == CodeVariant::Default {
        return view()
            .flex_row()
            .px(px(4.0))
            .rounded(RADIUS)
            .bg(move || theme().muted)
            .child(mono(props.text, move || metric().0))
            .into_element();
    }
    let cap = move |key: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        view()
            .h(move || px(metric().1))
            .min_w(move || px(metric().1))
            .px(px(6.0))
            .items_center()
            .justify_center()
            .rounded(RADIUS)
            .border(LINE)
            .border_b(px(2.0))
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .child(mono(move || key.get(), move || metric().0))
    };
    view()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .role(AccessibilityRole::Text)
        .label(props.text)
        .child(each(move || keys(&props.text.get()), |k| k.clone(), cap))
        .into_element()
}

alias!(
    Code,
    CodeVariant::Kbd,
    #[doc = "A key or a combination of keys as caps: `Ctrl + S`."]
    Kbd
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combination_splits_into_keys() {
        assert_eq!(keys("Ctrl + Shift + S"), ["Ctrl", "Shift", "S"]);
        assert_eq!(keys("Esc"), ["Esc"]);
    }
}
