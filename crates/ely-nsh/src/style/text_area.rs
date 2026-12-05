//! TextArea: several lines of text under a small label, with a character count; AutoGrowInput is its alias.

use nsh_base::theme;
use nsh_core::{element::input, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    resolve,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, TEXT_LABEL, WEIGHT_BODY},
    typography::label,
};
use crate::alias;
use crate::headless::motion::QUICK_MS;

/// The look of a [`TextArea`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextAreaVariant {
    /// A fixed height that scrolls.
    #[default]
    Default,
    /// One line that grows with the text up to a cap, then scrolls (AutoGrowInput).
    AutoGrow,
}

/// The props of [`TextArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextAreaProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TextAreaVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Read only and dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// At most this many characters, counted under the field; 0: no limit and no count.
    #[prop(default)]
    pub max_length: Prop<u32>,
}

/// The events of a [`TextArea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextAreaEvent {
    /// The text changed.
    Change(SharedString),
}

/// Fixed height, cap of a growing field, padding and text size of each step.
pub(crate) fn metrics(size: Size) -> (f32, f32, f32, f32) {
    match size {
        Size::Small => (80.0, 160.0, 8.0, 12.0),
        Size::Default => (120.0, 240.0, 12.0, 14.0),
        Size::Large => (160.0, 320.0, 16.0, 16.0),
    }
}

/// `count/limit` in monospace, for the corner under the field.
pub(crate) fn count(text: &str, limit: u32) -> String {
    format!("{}/{limit}", text.chars().count())
}

/// Several lines in a hairline frame; the count under it lights in the accent at the limit.
#[component]
pub fn TextArea(props: TextAreaProps, cx: Scope<TextAreaEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let metric = move || metrics(props.size.get());
    let grows = move || props.variant.get() == TextAreaVariant::AutoGrow;
    let limit = move || props.max_length.get();
    let full = move || limit() > 0 && props.value.get().chars().count() as u32 >= limit();
    let field = input()
        .multiline(true)
        .value(move || props.value.get().to_string())
        .placeholder(move || props.placeholder.get().to_string())
        .placeholder_color(move || resolve(theme().muted_foreground))
        .caret_color(move || resolve(theme().primary))
        .optional_label(move || Some(spoken()))
        .max_length(move || if limit() == 0 { u32::MAX } else { limit() })
        .readonly(props.disabled)
        .disabled(props.disabled)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_BODY)
        .text_size(move || px(metric().3))
        .line_height(move || px(metric().3 + 8.0))
        .text_color(move || theme().foreground)
        .w_full()
        .h(move || {
            if grows() {
                Length::Auto
            } else {
                px(touch_height(metric().0)).into()
            }
        })
        .min_h(move || px(touch_height(0.0)))
        .max_h(move || px(metric().1))
        .p(move || px(metric().2))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus(|s| s.border_color(move || theme().ring))
        .on_change(move |t: &str| cx.emit(TextAreaEvent::Change(t.to_owned().into())));
    let counter = move || {
        text(move || SharedString::from(count(&props.value.get(), limit())))
            .font_family(FONT_MONO.family)
            .tabular_nums()
            .text_size(TEXT_LABEL)
            .self_end()
            .text_color(move || {
                if full() {
                    theme().primary
                } else {
                    theme().muted_foreground
                }
            })
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(field)
        .child(when(move || limit() > 0, counter))
}

alias!(
    TextArea,
    TextAreaVariant::AutoGrow,
    #[doc = "A field that starts at one line and grows with the text up to a cap."]
    AutoGrowInput
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::tokens::GRID;

    #[test]
    fn heights_sit_on_the_grid_and_the_cap_doubles_the_fixed_height() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (fixed, cap, pad, _) = metrics(size);
            assert_eq!([fixed % GRID.0, cap % GRID.0, pad % GRID.0], [0.0; 3]);
            assert_eq!(cap, fixed * 2.0);
        }
    }

    #[test]
    fn the_count_reads_characters_not_bytes() {
        assert_eq!(count("héllo", 280), "5/280");
        assert_eq!(count("", 10), "0/10");
    }
}
