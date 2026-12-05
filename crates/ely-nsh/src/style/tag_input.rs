//! TagInput: tags in a row before a field; Return or a comma adds one, Backspace in an empty field takes the last back.

use nsh_base::theme;
use nsh_core::{element::input, prelude::*};

use super::{
    adapt::touch_height,
    glyph::Glyph,
    icon_button::icon_button,
    resolve,
    tokens::{FONT_MONO, FONT_SANS, LINE, RADIUS, SPACE_SMALL, Size, WEIGHT_VALUE},
    typography::label,
};
use crate::copy;
use crate::headless::{motion::QUICK_MS, tags};

/// The look of a [`TagInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagInputVariant {
    /// Tags in hairline frames.
    #[default]
    Default,
}

/// The props of [`TagInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagInputProps {
    /// The name above it, uppercased; also what screen readers call the field.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tags; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Shown in the field while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TagInputVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No edits; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`TagInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagInputEvent {
    /// A tag was added or removed: the tags now.
    Change(Vec<SharedString>),
}

/// Row height, padding and text size of each step.
fn metrics(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (32.0, 4.0, 12.0),
        Size::Default => (40.0, 4.0, 14.0),
        Size::Large => (48.0, 8.0, 16.0),
    }
}

/// `a11y.remove_tag` with the tag in it.
fn remove_label(tag: &str) -> SharedString {
    copy::REMOVE_TAG.replace("{tag}", tag).into()
}

/// Tags that wrap inside one hairline frame, the field after the last.
#[component]
pub fn TagInput(props: TagInputProps, cx: Scope<TagInputEvent>) -> impl IntoElement {
    let draft = signal(String::new());
    let metric = move || metrics(props.size.get());
    let add = move |text: &str| {
        if let Some(next) = tags::add(&props.value.get_untracked(), text) {
            cx.emit(TagInputEvent::Change(next));
        }
        draft.set(String::new());
    };
    let chip = move |tag: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        view()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .pl(px(8.0))
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .child(
                text(move || tag.get())
                    .font_family(FONT_MONO.family)
                    .text_size(move || px(metric().2 - 2.0))
                    .text_color(move || theme().foreground),
            )
            .child(
                icon_button()
                    .glyph(Glyph::Close)
                    .label(move || remove_label(&tag.get()))
                    .size(Size::Small)
                    .disabled(props.disabled)
                    .on_press(move || {
                        cx.emit(TagInputEvent::Change(tags::remove(
                            &props.value.get_untracked(),
                            index.get_untracked(),
                        )))
                    }),
            )
    };
    let field = input()
        .flex_1()
        .min_w(px(96.0))
        .h(move || px(touch_height(metric().0 - 8.0)))
        .value(move || draft.get())
        .placeholder(move || props.placeholder.get().to_string())
        .placeholder_color(move || resolve(theme().muted_foreground))
        .caret_color(move || resolve(theme().primary))
        .optional_label(move || Some(props.label.get()))
        .readonly(props.disabled)
        .disabled(props.disabled)
        .font_family(FONT_SANS.family)
        .font_weight(WEIGHT_VALUE)
        .text_size(move || px(metric().2))
        .text_color(move || theme().foreground)
        .on_change(move |t: &str| {
            if tags::ends_tag(t) {
                add(t);
            } else {
                draft.set(t.to_owned());
            }
        })
        .on_submit(move |t: &str| add(t))
        .on_key_press(move |key: &str| {
            let current = props.value.get_untracked();
            if key == "Backspace" && draft.get_untracked().is_empty() && !current.is_empty() {
                cx.emit(TagInputEvent::Change(tags::remove(
                    &current,
                    current.len() - 1,
                )));
            }
        });
    let frame = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(4.0))
        .min_h(move || px(touch_height(metric().0)))
        .p(move || px(metric().1))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.border_color(move || theme().muted_foreground))
        .focus_within(|s| s.border_color(move || theme().ring))
        .child(each(move || props.value.get(), |tag| tag.clone(), chip))
        .child(field);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::tokens::GRID;

    #[test]
    fn rows_sit_on_the_grid_and_the_label_names_the_tag() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (row, pad, _) = metrics(size);
            assert_eq!([row % GRID.0, pad % GRID.0], [0.0, 0.0]);
        }
        assert!(remove_label("drums").contains("drums"));
    }
}
