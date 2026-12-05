//! Design tokens: the 4pt grid, hairlines, radii, 1.5x spacing, the faces and the type scale.

use nsh_core::{element::FontAsset, prelude::*};

/// Geist, the grotesk; SIL Open Font License 1.1 (`assets/fonts/OFL.txt`).
pub const FONT_SANS: FontAsset = asset!("fonts/Geist-Regular.woff2");
/// Geist Mono, for values; same license.
pub const FONT_MONO: FontAsset = asset!("fonts/GeistMono-Regular.woff2");

pub const WEIGHT_TITLE: FontWeight = FontWeight::BOLD;
pub const WEIGHT_LABEL: FontWeight = FontWeight::MEDIUM;
pub const WEIGHT_VALUE: FontWeight = FontWeight::NORMAL;
pub const WEIGHT_BODY: FontWeight = FontWeight::LIGHT;

pub const GRID: Points = px(4.0);
pub const LINE: Points = px(1.0);
pub const RADIUS: Points = px(2.0);
pub const RADIUS_LARGE: Points = px(8.0);

pub const SPACE_SMALL: Points = px(12.0);
pub const SPACE: Points = px(24.0);
pub const SPACE_LARGE: Points = px(36.0);

pub const TEXT_LABEL: Points = px(10.0);
pub const TEXT_CAPTION: Points = px(12.0);
pub const TEXT_BODY: Points = px(14.0);
pub const TEXT_TITLE: Points = px(16.0);
pub const TEXT_HEADING: Points = px(24.0);
pub const TEXT_DISPLAY: Points = px(40.0);

pub const LEADING_LABEL: Points = px(12.0);
pub const LEADING_CAPTION: Points = px(16.0);
pub const LEADING_BODY: Points = px(20.0);
pub const LEADING_TITLE: Points = px(24.0);
pub const LEADING_HEADING: Points = px(32.0);
pub const LEADING_DISPLAY: Points = px(48.0);

pub const LABEL_TRACKING: f32 = 0.08;

/// The size of a control, in three steps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum Size {
    #[default]
    Default,
    Small,
    Large,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on_grid(length: Points) -> bool {
        length.0 % GRID.0 == 0.0
    }

    #[test]
    fn lengths_sit_on_the_grid() {
        for length in [
            GRID,
            SPACE_SMALL,
            SPACE,
            SPACE_LARGE,
            LEADING_LABEL,
            LEADING_CAPTION,
            LEADING_BODY,
            LEADING_TITLE,
            LEADING_HEADING,
            LEADING_DISPLAY,
            RADIUS_LARGE,
        ] {
            assert!(on_grid(length), "{} is off the 4pt grid", length.0);
        }
    }

    #[test]
    fn radii_stay_at_or_under_eight() {
        const { assert!(RADIUS.0 <= 8.0 && RADIUS_LARGE.0 <= 8.0) };
    }

    #[test]
    fn spacing_is_one_and_a_half_regular() {
        assert_eq!(
            [SPACE_SMALL.0, SPACE.0, SPACE_LARGE.0],
            [8.0 * 1.5, 16.0 * 1.5, 24.0 * 1.5]
        );
    }

    #[test]
    fn lines_are_hairlines() {
        assert_eq!(LINE.0, 1.0);
    }
}
