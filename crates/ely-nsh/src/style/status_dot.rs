//! StatusDot: a dot that reports a status beside its name; LedIndicator is its LED alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    tokens::{LINE, RADIUS, Size},
    typography::label,
};
use crate::{
    alias, copy,
    headless::{
        motion::QUICK_MS,
        press::{cycle, cycle_cell},
    },
};

/// What a [`StatusDot`] reports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum Status {
    /// Stopped: unlit.
    #[default]
    Off,
    /// Running: lit in the accent.
    Active,
    /// Waiting: an accent outline.
    Idle,
    /// Failed: lit in the accent and blinking; under reduced motion it stays lit with an outer ring.
    Error,
}

/// The look of a [`StatusDot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatusDotVariant {
    /// A round dot before the name.
    #[default]
    Dot,
    /// A rectangular LED over the uppercase name (LedIndicator).
    Led,
}

/// The props of [`StatusDot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatusDotProps {
    /// What the dot reports on.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The status.
    #[prop(default)]
    pub status: Prop<Status>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StatusDotVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// One on, one off step of the error blink.
const BLINK_MS: f32 = 480.0;

/// The light's width and height.
fn light(variant: StatusDotVariant, size: Size) -> (f32, f32) {
    match (variant, size) {
        (StatusDotVariant::Dot, Size::Small) => (6.0, 6.0),
        (StatusDotVariant::Dot, Size::Default) => (8.0, 8.0),
        (StatusDotVariant::Dot, Size::Large) => (12.0, 12.0),
        (StatusDotVariant::Led, Size::Small) => (8.0, 4.0),
        (StatusDotVariant::Led, Size::Default) => (12.0, 4.0),
        (StatusDotVariant::Led, Size::Large) => (16.0, 8.0),
    }
}

/// The word screen readers add after the name.
fn word(status: Status) -> &'static str {
    match status {
        Status::Off => copy::STATUS_OFF,
        Status::Active => copy::STATUS_ACTIVE,
        Status::Idle => copy::STATUS_IDLE,
        Status::Error => copy::STATUS_ERROR,
    }
}

/// The light fills with the accent when active, outlines it when idle, stays unlit when off, and flashes its fill on and off over an outlined light when failed; colors change in 120 ms.
#[component]
pub fn StatusDot(props: StatusDotProps) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let status = move || props.status.get();
    let size = move || light(variant, props.size.get());
    let lit = move || matches!(status(), Status::Active | Status::Error);
    let dot = move |blink: bool| {
        let face = view()
            .relative()
            .overflow_hidden()
            .w(move || px(size().0))
            .h(move || px(size().1))
            .rounded(move || {
                if variant == StatusDotVariant::Dot {
                    px(size().0 / 2.0)
                } else {
                    RADIUS
                }
            })
            .border(LINE)
            .border_color(move || {
                if status() == Status::Off {
                    theme().border
                } else {
                    theme().primary
                }
            })
            .bg(move || {
                if lit() && !blink {
                    theme().primary
                } else {
                    theme().background
                }
            })
            .style_when(
                move || status() == Status::Error && reduce_motion(),
                |s| {
                    s.outline(LINE)
                        .outline_color(move || theme().primary)
                        .outline_offset(px(2.0))
                },
            )
            .transition_colors()
            .duration(QUICK_MS);
        if blink {
            face.child(
                view()
                    .absolute()
                    .inset_0()
                    .bg(move || theme().primary)
                    .bind_opacity(&cycle_cell(&cycle(2, BLINK_MS), 0, 2, 0.0)),
            )
        } else {
            face
        }
    };
    let failed = move || status() == Status::Error;
    let spoken = move || SharedString::from(format!("{}, {}", props.label.get(), word(status())));
    let base = view()
        .items_center()
        .role(AccessibilityRole::Text)
        .label(spoken)
        .child(when(failed, move || dot(true)))
        .child(when(move || !failed(), move || dot(false)));
    match variant {
        StatusDotVariant::Dot => base.flex_row().gap(px(8.0)).child(label(props.label)),
        StatusDotVariant::Led => base.flex_col().gap(px(8.0)).child(label(props.label)),
    }
}

alias!(
    StatusDot,
    StatusDotVariant::Led,
    #[doc = "A rectangular LED over its uppercase name."]
    LedIndicator
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_sit_on_the_grid() {
        for v in [StatusDotVariant::Dot, StatusDotVariant::Led] {
            for s in [Size::Small, Size::Default, Size::Large] {
                let (w, h) = light(v, s);
                assert_eq!((w % 2.0, h % 2.0), (0.0, 0.0));
            }
        }
    }

    #[test]
    fn every_status_has_its_own_word() {
        let words = [Status::Off, Status::Active, Status::Idle, Status::Error].map(word);
        for (i, a) in words.iter().enumerate() {
            assert!(words[i + 1..].iter().all(|b| a != b));
        }
    }
}
