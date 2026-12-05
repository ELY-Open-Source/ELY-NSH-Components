//! Desktop and phone: one component, sized for a pointer on desktops and for a finger on phones.

use nsh_core::{EdgeInsets, prelude::*};

/// The smallest area a finger hits reliably on phones.
pub const TOUCH_TARGET: Points = px(44.0);

/// Whether a `width` × `height` control, grown by `slop`, meets the phone touch target.
pub fn meets_touch_target(width: Points, height: Points, slop: EdgeInsets) -> bool {
    width.0 + slop.left.0 + slop.right.0 >= TOUCH_TARGET.0
        && height.0 + slop.top.0 + slop.bottom.0 >= TOUCH_TARGET.0
}

/// The hit slop that grows a `width` × `height` control to the touch target on phones, without changing its layout; none on desktops.
pub fn touch_slop(width: Points, height: Points, desktop: bool) -> EdgeInsets {
    let grow = |side: Points| {
        if desktop {
            px(0.0)
        } else {
            px(((TOUCH_TARGET.0 - side.0).max(0.0) / 2.0).ceil())
        }
    };
    EdgeInsets {
        top: grow(height),
        right: grow(width),
        bottom: grow(height),
        left: grow(width),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_controls_grow_to_the_target_on_phones() {
        for (w, h) in [(20.0, 20.0), (31.0, 44.0), (12.0, 90.0), (44.0, 44.0)] {
            let slop = touch_slop(px(w), px(h), false);
            assert!(meets_touch_target(px(w), px(h), slop), "{w}x{h}");
        }
        let slop = touch_slop(px(20.0), px(20.0), false);
        assert_eq!(slop.left.0, 12.0);
    }

    #[test]
    fn desktops_keep_the_drawn_size() {
        let slop = touch_slop(px(20.0), px(20.0), true);
        assert_eq!(
            [slop.top.0, slop.right.0, slop.bottom.0, slop.left.0],
            [0.0; 4]
        );
    }
}
