//! Controls shown by intent: a region's secondary actions stay hidden until the pointer hovers it,
//! focus enters it, a press starts in it, or a scroll brings it near. The states switch natively.

use nsh_core::{element::StyleRefinement, prelude::*};

use super::motion::QUICK_MS;

/// Marks the area whose intent reveals the secondary actions inside it.
pub fn region<E: Styled>(area: E) -> E {
    area.group()
}

/// Hides `actions` until their region shows intent; hidden, they take no touches, and focus still reaches them.
pub fn secondary<E: Styled>(actions: E, near: impl IntoReactive<bool>) -> E {
    let shown = |s: StyleRefinement| s.opacity(1.0).pointer_events(PointerEvents::Auto);
    actions
        .opacity(0.0)
        .pointer_events(PointerEvents::None)
        .group_hover(shown)
        .group_focus_within(shown)
        .group_active(shown)
        .style_when(near, shown)
        .transition_opacity()
        .duration(QUICK_MS)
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
        let style = secondary(StyleRefinement::default(), false);
        assert!(declares(&style, 0, "Value(Opacity, Number(0.0))").is_some());
        assert!(declares(&style, 0, "Value(PointerEvents, PointerEvents(Some(None)))").is_some());
        assert!(declares(&style, 0, VISIBLE).is_none());
    }

    #[test]
    fn hover_focus_inside_and_a_press_each_reveal_them() {
        let style = secondary(StyleRefinement::default(), false);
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
        let style = secondary(StyleRefinement::default(), true);
        let hidden = declares(&style, 0, "Value(Opacity, Number(0.0))").unwrap();
        let shown = declares(&style, 0, VISIBLE).expect("near shows them");
        assert!(shown > hidden, "the later declaration wins");
        let bound = secondary(StyleRefinement::default(), || false);
        assert!(
            format!("{bound:?}").contains("bound: 1"),
            "a reactive near follows its signal"
        );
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
