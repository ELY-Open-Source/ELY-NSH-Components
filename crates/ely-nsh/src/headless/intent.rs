//! Controls shown by intent: a region's secondary actions stay hidden until the pointer hovers it,
//! focus enters it, a press starts in it, or a scroll brings it near. The states switch natively.

use nsh_core::{
    element::{StyleRefinement, is_desktop},
    prelude::*,
};

use super::motion::QUICK_MS;

/// Marks the area whose intent reveals the secondary actions inside it.
pub fn region<E: Styled>(area: E) -> E {
    area.group()
}

/// The intent styles that show a hidden control.
pub fn shown(s: StyleRefinement) -> StyleRefinement {
    s.opacity(1.0).pointer_events(PointerEvents::Auto)
}

/// A wrapper that hides what it holds: transparent and passing touches through, while the controls inside keep their own pointer events and stay key stops wherever NSH gives views focus (A20).
pub fn concealed() -> View {
    hidden(view())
}

fn hidden<E: Styled>(wrapper: E) -> E {
    wrapper
        .opacity(0.0)
        .pointer_events(PointerEvents::None)
        .transition_opacity()
        .duration(QUICK_MS)
}

fn revealed<E: Styled>(wrapper: E, near: impl IntoReactive<bool>) -> E {
    wrapper
        .group_hover(shown)
        .group_focus_within(shown)
        .group_active(shown)
        .style_when(near, shown)
}

/// Off desktop there is no hover and a press ends on lift, so the actions always show.
fn on_touch<E: Styled>(wrapper: E, touch: bool) -> E {
    if touch {
        wrapper.opacity(1.0).pointer_events(PointerEvents::Auto)
    } else {
        wrapper
    }
}

/// Hides `actions` until their region shows intent; hidden, they take no touches, and focus still reaches them. Off desktop they always show.
pub fn secondary(actions: impl IntoElement, near: impl IntoReactive<bool>) -> View {
    on_touch(revealed(concealed(), near), !is_desktop()).child(actions)
}

/// Whether a region from `top` to `bottom`, in viewport coordinates, crosses the middle third of a viewport `height` tall.
pub fn near(top: Points, bottom: Points, height: Points) -> bool {
    top.0 < height.0 * 2.0 / 3.0 && bottom.0 > height.0 / 3.0
}

#[cfg(test)]
mod tests {
    use nsh_core::tailwind::state::{FOCUS_WITHIN, HOVERED, PRESSED};

    use super::*;

    /// The declaration of `value` under a group state, as NSH v0.4.0 prints a refinement.
    fn declares(style: &StyleRefinement, group_states: u16, value: &str) -> Option<usize> {
        let variant =
            format!("Variant {{ states: 0, group_states: {group_states}, group: 0, dark: false }}");
        format!("{style:?}").find(&format!("{variant}, {value})"))
    }

    const VISIBLE: &str = "Value(Opacity, Number(1.0))";
    const TOUCHABLE: &str = "Value(PointerEvents, PointerEvents(Some(Auto)))";

    #[test]
    fn secondary_actions_start_hidden_and_untouchable() {
        let style = revealed(hidden(StyleRefinement::default()), false);
        assert!(declares(&style, 0, "Value(Opacity, Number(0.0))").is_some());
        assert!(declares(&style, 0, "Value(PointerEvents, PointerEvents(Some(None)))").is_some());
        assert!(declares(&style, 0, VISIBLE).is_none());
    }

    #[test]
    fn hover_focus_inside_and_a_press_each_reveal_them() {
        let style = revealed(hidden(StyleRefinement::default()), false);
        for state in [HOVERED, FOCUS_WITHIN, PRESSED] {
            assert!(declares(&style, state, VISIBLE).is_some(), "state {state}");
            assert!(
                declares(&style, state, TOUCHABLE).is_some(),
                "state {state}"
            );
        }
    }

    #[test]
    fn being_near_reveals_them_over_the_hidden_default() {
        let style = revealed(hidden(StyleRefinement::default()), true);
        let off = declares(&style, 0, "Value(Opacity, Number(0.0))").unwrap();
        let on = declares(&style, 0, VISIBLE).expect("near shows them");
        assert!(on > off, "the later declaration wins");
        let bound = revealed(hidden(StyleRefinement::default()), || false);
        assert!(
            format!("{bound:?}").contains("bound: 1"),
            "a reactive near follows its signal"
        );
    }

    #[test]
    fn off_desktop_they_always_show() {
        let touch = on_touch(revealed(hidden(StyleRefinement::default()), false), true);
        let off = declares(&touch, 0, "Value(Opacity, Number(0.0))").unwrap();
        let on = declares(&touch, 0, VISIBLE).expect("touch shows them");
        assert!(on > off && declares(&touch, 0, TOUCHABLE).is_some());
        let desk = on_touch(revealed(hidden(StyleRefinement::default()), false), false);
        assert!(declares(&desk, 0, VISIBLE).is_none());
    }

    #[test]
    fn a_region_across_the_middle_third_is_near() {
        let height = px(900.0);
        assert!(near(px(400.0), px(460.0), height));
        assert!(near(px(250.0), px(310.0), height));
        assert!(near(px(0.0), px(900.0), height));
    }

    #[test]
    fn a_region_at_the_edges_is_not_near() {
        let height = px(900.0);
        assert!(!near(px(0.0), px(300.0), height));
        assert!(!near(px(600.0), px(700.0), height));
        assert!(!near(px(-200.0), px(-100.0), height));
    }
}
