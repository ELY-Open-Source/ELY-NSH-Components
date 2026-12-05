//! InlineEdit: text that becomes a field when pressed; Return or leaving commits, Escape cancels.

use nsh_base::theme;
use nsh_core::{element::input, keymap::When, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    resolve,
    tokens::{FONT_SANS, LINE, Size, WEIGHT_BODY, WEIGHT_TITLE},
};
use crate::headless::motion::QUICK_MS;

/// The look of an [`InlineEdit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InlineEditVariant {
    /// Running text: light.
    #[default]
    Default,
    /// A title: bold and dark.
    Title,
}

/// The props of [`InlineEdit`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InlineEditProps {
    /// What screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The text; the app owns it and hears `onChange` when an edit is committed.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Shown while the text is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<InlineEditVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Not editable.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of an [`InlineEdit`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InlineEditEvent {
    /// An edit was committed with other text.
    Change(SharedString),
}

/// Height and text size of each step and look.
fn metrics(size: Size, variant: InlineEditVariant) -> (f32, f32) {
    let text = match size {
        Size::Small => 12.0,
        Size::Default => 14.0,
        Size::Large => 16.0,
    };
    match variant {
        InlineEditVariant::Default => (text * 2.0 + 4.0, text),
        InlineEditVariant::Title => (text * 2.0 + 12.0, text + 6.0),
    }
}

/// The draft becomes the value only when it differs.
pub(crate) fn committed(draft: &str, value: &str) -> Option<SharedString> {
    (draft != value).then(|| draft.to_owned().into())
}

/// Text that edits in place: the hairline under it appears on hover and stays while editing.
#[component]
pub fn InlineEdit(props: InlineEditProps, cx: Scope<InlineEditEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let editing = signal(false);
    let draft = signal(String::new());
    let metric = move || metrics(props.size.get(), props.variant.get());
    let weight = match props.variant.get_untracked() {
        InlineEditVariant::Default => WEIGHT_BODY,
        InlineEditVariant::Title => WEIGHT_TITLE,
    };
    let commit = move || {
        if !editing.get_untracked() || props.disabled.get_untracked() {
            return;
        }
        editing.set(false);
        if let Some(text) = committed(&draft.get_untracked(), &props.value.get_untracked()) {
            cx.emit(InlineEditEvent::Change(text));
        }
    };
    effect(move || {
        if props.disabled.get() && editing.get_untracked() {
            log::info!(target: "ely_nsh::inline_edit", "disabled while editing; the draft is dropped");
            editing.set(false);
        }
    });
    let shown = move || {
        let value = props.value.get();
        if value.is_empty() {
            props.placeholder.get()
        } else {
            value
        }
    };
    let rest = move || {
        nsh_base::button()
            .disabled(props.disabled)
            .accessibility_label(move || {
                Some(format!("{}, {}", spoken(), props.value.get()).into())
            })
            .on_press(move || {
                draft.set(props.value.get_untracked().to_string());
                editing.set(true);
            })
            .h(move || px(touch_height(metric().0)))
            .justify_center()
            .border_b(LINE)
            .border_color(AdaptiveColor::TRANSPARENT)
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.border_color(move || theme().border))
            .focus(|s| s.border_color(move || theme().ring))
            .child(
                text(shown)
                    .font_family(FONT_SANS.family)
                    .font_weight(weight)
                    .text_size(move || px(metric().1))
                    .text_color(move || {
                        if props.value.get().is_empty()
                            || props.variant.get() == InlineEditVariant::Default
                        {
                            theme().muted_foreground
                        } else {
                            theme().foreground
                        }
                    }),
            )
    };
    let field = move || {
        // Escape edits text by default, so the binding must fire inside the field; the draft resets first, so the blur that follows commits nothing.
        let always = KeyOptions {
            when: When::Always,
            ..KeyOptions::default()
        };
        on_key_with("escape", always, move |_| {
            draft.set(props.value.get_untracked().to_string());
            editing.set(false);
        });
        input()
            .auto_focus(true)
            .value(move || draft.get())
            .placeholder(move || props.placeholder.get().to_string())
            .placeholder_color(move || resolve(theme().muted_foreground))
            .caret_color(move || resolve(theme().primary))
            .optional_label(move || Some(spoken()))
            .font_family(FONT_SANS.family)
            .font_weight(weight)
            .text_size(move || px(metric().1))
            .text_color(move || theme().foreground)
            .h(move || px(touch_height(metric().0)))
            .border_b(LINE)
            .border_color(move || theme().ring)
            .readonly(props.disabled)
            .disabled(props.disabled)
            .on_change(move |t: &str| draft.set(t.to_owned()))
            .on_submit(move |_: &str| commit())
            .on_blur(commit)
    };
    view()
        .child(when(move || editing.get(), field))
        .child(when(move || !editing.get(), rest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::tokens::GRID;

    #[test]
    fn heights_sit_on_the_grid_and_titles_outsize_text() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let (body, body_text) = metrics(size, InlineEditVariant::Default);
            let (title, title_text) = metrics(size, InlineEditVariant::Title);
            assert_eq!([body % GRID.0, title % GRID.0], [0.0, 0.0]);
            assert!(title_text > body_text);
        }
    }

    #[test]
    fn only_other_text_commits() {
        assert_eq!(committed("Kick", "Kick"), None);
        assert_eq!(committed("Kick 2", "Kick"), Some("Kick 2".into()));
    }
}
