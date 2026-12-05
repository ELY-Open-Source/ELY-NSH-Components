//! NumberDisplay: a value in monospace under its uppercase name; MonoReadout is its zero-padded readout alias.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    tokens::{
        FONT_MONO, LABEL_TRACKING, LEADING_DISPLAY, LEADING_HEADING, LEADING_TITLE, SPACE_SMALL,
        Size, TEXT_DISPLAY, TEXT_HEADING, TEXT_LABEL, TEXT_TITLE, WEIGHT_LABEL, WEIGHT_VALUE,
    },
    typography::label,
};
use crate::alias;

/// The look of a [`NumberDisplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NumberDisplayVariant {
    /// Thousands grouped with commas.
    #[default]
    Default,
    /// Padded with zeros to a fixed count of whole digits, the padding dimmed, as a hardware readout (MonoReadout).
    Readout,
}

/// The props of [`NumberDisplay`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberDisplayProps {
    /// The number.
    #[prop(default)]
    pub value: Prop<f64>,
    /// Digits after the point.
    #[prop(default)]
    pub decimals: Prop<u32>,
    /// Whole digits a readout pads to.
    #[prop(default = 4)]
    pub digits: Prop<u32>,
    /// The unit after the value; empty shows none.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// The name above the value; empty shows none.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<NumberDisplayVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The value cut into its sign, the dimmed padding and the lit digits.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Parts {
    sign: &'static str,
    padding: String,
    digits: String,
}

/// Commas between groups of three whole digits.
fn grouped(whole: &str) -> String {
    let mut out = String::with_capacity(whole.len() + whole.len() / 3);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `value` with `decimals` places, grouped or padded to `digits` whole digits; a non-finite value reads as dashes.
fn parts(value: f64, decimals: u32, digits: u32, variant: NumberDisplayVariant) -> Parts {
    if !value.is_finite() {
        return Parts {
            sign: "",
            padding: String::new(),
            digits: "-".repeat(digits.max(1) as usize),
        };
    }
    let fixed = format!("{:.*}", decimals as usize, value.abs());
    let negative = value < 0.0 && fixed.chars().any(|c| c.is_ascii_digit() && c != '0');
    let (whole, fraction) = fixed
        .split_once('.')
        .map_or((fixed.as_str(), None), |(w, f)| (w, Some(f)));
    let (padding, whole) = match variant {
        NumberDisplayVariant::Default => (String::new(), grouped(whole)),
        NumberDisplayVariant::Readout => (
            "0".repeat((digits as usize).saturating_sub(whole.len())),
            whole.to_owned(),
        ),
    };
    Parts {
        sign: if negative { "-" } else { "" },
        padding,
        digits: fraction.map_or(whole.clone(), |f| format!("{whole}.{f}")),
    }
}

/// Type size and leading of the value at a size.
fn metrics(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (TEXT_TITLE, LEADING_TITLE),
        Size::Default => (TEXT_HEADING, LEADING_HEADING),
        Size::Large => (TEXT_DISPLAY, LEADING_DISPLAY),
    }
}

/// The value in monospace with tabular figures; screen readers hear the name, the number and the unit.
#[component]
pub fn NumberDisplay(props: NumberDisplayProps) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let shown = move || {
        parts(
            props.value.get(),
            props.decimals.get(),
            props.digits.get(),
            props.variant.get(),
        )
    };
    let run = |content: Box<dyn Fn() -> String>, dim: bool| {
        text(move || SharedString::from(content())).text_color(move || {
            if dim {
                theme().muted_foreground
            } else {
                theme().foreground
            }
        })
    };
    let value = text("")
        .font_family(FONT_MONO.family)
        .font_weight(WEIGHT_VALUE)
        .tabular_nums()
        .text_size(move || metric().0)
        .line_height(move || metric().1)
        .child(run(Box::new(move || shown().sign.to_owned()), false))
        .child(run(Box::new(move || shown().padding), true))
        .child(run(Box::new(move || shown().digits), false));
    let unit = text(props.unit)
        .font_family(FONT_MONO.family)
        .font_weight(WEIGHT_LABEL)
        .uppercase()
        .text_size(TEXT_LABEL)
        .letter_spacing(px(TEXT_LABEL.0 * LABEL_TRACKING))
        .text_color(move || theme().muted_foreground);
    let spoken = move || {
        let p = shown();
        let number = format!("{}{}", p.sign, p.digits.replace(',', ""));
        let words = [
            props.label.get().to_string(),
            number,
            props.unit.get().to_string(),
        ];
        SharedString::from(
            words
                .iter()
                .filter(|w| !w.is_empty())
                .cloned()
                .collect::<Vec<_>>()
                .join(" "),
        )
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Text)
        .label(spoken)
        .child(label(props.label).style_when(move || props.label.get().is_empty(), |s| s.hidden()))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(8.0))
                .child(value)
                .child(unit.style_when(move || props.unit.get().is_empty(), |s| s.hidden())),
        )
}

alias!(
    NumberDisplay,
    NumberDisplayVariant::Readout,
    #[doc = "A readout: whole digits padded with dimmed zeros to a fixed width."]
    MonoReadout
);

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(value: f64, decimals: u32, digits: u32, variant: NumberDisplayVariant) -> String {
        let p = parts(value, decimals, digits, variant);
        format!("{}[{}]{}", p.sign, p.padding, p.digits)
    }

    #[test]
    fn default_groups_thousands_and_fixes_decimals() {
        let d = NumberDisplayVariant::Default;
        assert_eq!(shown(1234567.891, 2, 4, d), "[]1,234,567.89");
        assert_eq!(shown(999.0, 0, 4, d), "[]999");
        assert_eq!(shown(-1000.0, 1, 4, d), "-[]1,000.0");
    }

    #[test]
    fn a_readout_pads_whole_digits_with_dimmed_zeros() {
        let r = NumberDisplayVariant::Readout;
        assert_eq!(shown(120.5, 1, 4, r), "[0]120.5");
        assert_eq!(shown(-7.0, 0, 3, r), "-[00]7");
        assert_eq!(shown(12345.0, 0, 3, r), "[]12345");
    }

    #[test]
    fn negative_zero_and_non_finite_values_read_plainly() {
        let d = NumberDisplayVariant::Default;
        assert_eq!(shown(-0.001, 1, 4, d), "[]0.0");
        assert_eq!(
            shown(f64::NAN, 0, 3, NumberDisplayVariant::Readout),
            "[]---"
        );
    }
}
