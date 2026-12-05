//! Desktop and phone: one component, sized for a pointer on desktops and for a finger on phones.

use nsh_core::{element::is_desktop, prelude::*};

/// The smallest area a finger hits reliably on phones.
pub const TOUCH_TARGET: Points = px(44.0);

/// The pressable box of a control: at least the touch target on phones and tablets, its drawing centered; desktops keep the drawn size.
pub fn touch_target<E: Styled>(control: E) -> E {
    touch_target_on(control, is_desktop())
}

/// [`touch_target`] for a given idiom; NSH's `hitSlop` is not read by its web renderer, so the box itself grows.
pub fn touch_target_on<E: Styled>(control: E, desktop: bool) -> E {
    if desktop {
        return control;
    }
    control
        .min_w(TOUCH_TARGET)
        .min_h(TOUCH_TARGET)
        .items_center()
        .justify_center()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::StyleRefinement;

    #[test]
    fn phones_grow_the_box_to_the_target() {
        let centered = |side: f32| {
            StyleRefinement::default()
                .min_w(px(side))
                .min_h(px(side))
                .items_center()
                .justify_center()
        };
        let phone = touch_target_on(StyleRefinement::default(), false);
        assert_eq!(phone, centered(44.0));
        assert_ne!(phone, centered(40.0));
    }

    #[test]
    fn desktops_keep_the_drawn_size() {
        assert_eq!(
            touch_target_on(StyleRefinement::default(), true),
            StyleRefinement::default()
        );
    }
}
