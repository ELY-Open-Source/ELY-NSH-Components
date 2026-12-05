//! Counter: a running count in segment digits under its name; each new count rolls in over 200 ms.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    segment::Readout,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::headless::{
    motion::{ENTER_MS, animate, ease_out},
    range::ValueRange,
};

/// The props of [`Counter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CounterProps {
    /// What it counts, uppercased above the digits; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The count; held to 0 and the largest count its digits show.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Digits shown, 1 to 6.
    #[prop(default = 3)]
    pub digits: Prop<u32>,
    /// Small, default or large digits.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The range the digits cover: 0 to all nines.
fn span(digits: u32) -> ValueRange {
    let digits = digits.clamp(1, 6) as i32;
    ValueRange::new(0.0, 10f64.powi(digits) - 1.0, 1.0)
}

fn digit(size: Size) -> f32 {
    match size {
        Size::Small => 16.0,
        Size::Default => 24.0,
        Size::Large => 40.0,
    }
}

/// The digits draw the count as it eases on the UI thread; screen readers hear the name and the count.
#[component]
pub fn Counter(props: CounterProps) -> impl IntoElement {
    let range = move || span(props.digits.get());
    let held = move || range().clamp(props.value.get() as f64) as f32;
    let shown = animated_value(untracked(held));
    effect(move || {
        animate(shown, held(), ENTER_MS, ease_out());
    });
    let height = move || digit(props.size.get());
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Text)
        .label(move || SharedString::from(format!("{}, {}", props.label.get(), held())))
        .child(label(props.label))
        .child(
            canvas(move || {
                Readout::of(range(), height()).draw(
                    Painter::new(),
                    shown.node(),
                    0.0,
                    0.0,
                    theme().foreground,
                )
            })
            .w(move || px(Readout::of(range(), height()).width()))
            .h(move || px(height())),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_cover_all_nines_and_hold_their_bounds() {
        assert_eq!(span(3).max(), 999.0);
        assert_eq!(span(0).max(), 9.0);
        assert_eq!(span(9).max(), 999_999.0);
        assert_eq!(span(2).clamp(140.0), 99.0);
    }
}
