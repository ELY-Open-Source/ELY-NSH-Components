//! Icon: one glyph from the library's set in the foreground; with a name it is an image, without one it is decorative.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    glyph::{Glyph, paint},
    resolve,
    tokens::Size,
};

/// The props of [`Icon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct IconProps {
    /// The glyph.
    #[prop(default)]
    pub glyph: Prop<Glyph>,
    /// What screen readers say; empty hides it from them.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The glyph's square side.
pub fn side(size: Size) -> f32 {
    match size {
        Size::Small => 16.0,
        Size::Default => 20.0,
        Size::Large => 24.0,
    }
}

/// The glyph drawn at its side in the foreground ink.
#[component]
pub fn Icon(props: IconProps) -> impl IntoElement {
    let side = move || side(props.size.get());
    canvas(move || paint(props.glyph.get(), side(), resolve(theme().foreground)))
        .size(move || px(side()))
        .flex_none()
        .role(AccessibilityRole::Image)
        .label(props.label)
        .accessibility_elements_hidden(move || props.label.get().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(side(s) % 4.0, 0.0);
        }
    }
}
