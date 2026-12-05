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
    use super::*;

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
