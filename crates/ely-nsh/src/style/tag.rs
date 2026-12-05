//! Tag: a name in monospace in a hairline chip, with a remove button when removable.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    glyph::Glyph,
    icon_button::icon_button,
    tokens::{FONT_MONO, LINE, RADIUS, Size},
};
use crate::copy;

/// The look of a [`Tag`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagVariant {
    /// The name alone.
    #[default]
    Default,
    /// The name and a remove button after it.
    Removable,
}

/// The props of [`Tag`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TagProps {
    /// The name.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TagVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The remove button takes no presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Tag`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagEvent {
    /// Its remove button was pressed.
    Remove,
}

/// Text size of each step.
fn text_size(size: Size) -> f32 {
    match size {
        Size::Small => 10.0,
        Size::Default => 12.0,
        Size::Large => 14.0,
    }
}

/// What screen readers call the remove button of `tag`.
pub fn remove_label(tag: &str) -> SharedString {
    copy::REMOVE_TAG.replace("{tag}", tag).into()
}

/// The chip TagInput lists its tags in; the remove button is an IconButton with the tag in its name.
#[component]
pub fn Tag(props: TagProps, cx: Scope<TagEvent>) -> impl IntoElement {
    let removable = props.variant.get_untracked() == TagVariant::Removable;
    view()
        .flex_row()
        .self_start()
        .items_center()
        .gap(px(4.0))
        .pl(px(8.0))
        .pr(px(if removable { 0.0 } else { 8.0 }))
        .min_h(px(24.0))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .child(
            text(props.text)
                .font_family(FONT_MONO.family)
                .text_size(move || px(text_size(props.size.get())))
                .text_color(move || theme().foreground),
        )
        .children(removable.then(|| {
            icon_button()
                .glyph(Glyph::Close)
                .label(move || remove_label(&props.text.get()))
                .size(Size::Small)
                .disabled(props.disabled)
                .on_press(move || cx.emit(TagEvent::Remove))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_remove_button_names_its_tag() {
        assert!(remove_label("Drums").contains("Drums"));
    }
}
