//! Desktop and phone: one component, sized for a pointer on desktops and for a finger on phones.

use nsh_core::{element::is_desktop, prelude::*};

use super::tokens::LINE;

/// The smallest area a finger hits reliably on phones.
pub const TOUCH_TARGET: Points = px(44.0);

/// The pressable box of a control: at least the touch target on phones and tablets, its drawing centered; desktops keep the drawn size.
pub fn touch_target<E: Styled>(control: E) -> E {
    touch_target_on(control, is_desktop())
}

/// A field's height: at least the touch target on phones and tablets, the drawn height on desktops.
pub fn touch_height(drawn: f32) -> f32 {
    touch_height_on(drawn, is_desktop())
}

/// The height of a bordered frame whose content box holds the editable element: that element reaches the touch target off desktop.
pub fn field_height(drawn: f32) -> f32 {
    field_height_on(drawn, is_desktop())
}

/// [`field_height`] for a given idiom.
pub fn field_height_on(drawn: f32, desktop: bool) -> f32 {
    if desktop {
        drawn
    } else {
        drawn.max(TOUCH_TARGET.0 + 2.0 * LINE.0)
    }
}

/// [`touch_height`] for a given idiom.
pub fn touch_height_on(drawn: f32, desktop: bool) -> f32 {
    if desktop {
        drawn
    } else {
        drawn.max(TOUCH_TARGET.0)
    }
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
    fn fields_reach_the_target_off_desktop() {
        assert_eq!(touch_height_on(32.0, false), 44.0);
        assert_eq!(touch_height_on(48.0, false), 48.0);
        assert_eq!(touch_height_on(32.0, true), 32.0);
    }

    #[test]
    fn a_framed_field_leaves_the_target_inside_its_hairlines() {
        assert_eq!(field_height_on(40.0, false) - 2.0 * LINE.0, 44.0);
        assert_eq!(field_height_on(40.0, true), 40.0);
    }

    #[test]
    fn desktops_keep_the_drawn_size() {
        assert_eq!(
            touch_target_on(StyleRefinement::default(), true),
            StyleRefinement::default()
        );
    }
}
