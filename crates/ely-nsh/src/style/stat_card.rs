//! StatCard: one metric, its uppercase name over a monospace value and its signed change; KpiStrip lines several up.

use nsh_base::theme;
use nsh_core::{element::is_desktop, geometry::relative, prelude::*};

use super::{
    tokens::{
        FONT_MONO, LEADING_DISPLAY, LEADING_HEADING, LEADING_TITLE, SPACE, SPACE_LARGE,
        SPACE_SMALL, Size, TEXT_DISPLAY, TEXT_HEADING, TEXT_TITLE, WEIGHT_VALUE,
    },
    typography::{label, value},
};
use crate::copy;

/// The look of a [`StatCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatCardVariant {
    /// The name over the value, the change under it.
    #[default]
    Default,
    /// The name at the start of one row, the value and change at its end.
    Inline,
}

/// The props of [`StatCard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StatCardProps {
    /// What the metric is, uppercased.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The figure as the app formats it, with its unit.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The signed change (`+4.2%`, `-12`); empty shows none.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StatCardVariant>,
    /// Small, default or large figures.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// One metric of a [`KpiStrip`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct KpiItem {
    /// What the metric is.
    pub label: SharedString,
    /// The figure with its unit.
    pub value: SharedString,
    /// The signed change; empty for none.
    pub delta: SharedString,
}

/// The props of [`KpiStrip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KpiStripProps {
    /// What screen readers call the strip.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The metrics, in order.
    #[prop(default)]
    pub items: Prop<Vec<KpiItem>>,
    /// Small, default or large figures.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A change falls when it starts with a minus sign.
pub fn falls(delta: &str) -> bool {
    delta.starts_with(['-', '−']) && !flat(delta)
}

/// A change is flat when its digits are all zeros.
pub fn flat(delta: &str) -> bool {
    let mut digits = delta.chars().filter(char::is_ascii_digit).peekable();
    digits.peek().is_some() && digits.all(|c| c == '0')
}

/// What a screen reader says for a metric.
fn spoken(label: &str, value: &str, delta: &str) -> SharedString {
    if delta.is_empty() {
        return format!("{label}, {value}").into();
    }
    let word = if flat(delta) {
        copy::STAT_FLAT
    } else if falls(delta) {
        copy::STAT_DOWN
    } else {
        copy::STAT_UP
    };
    format!("{label}, {value}, {}", word.replace("{n}", delta)).into()
}

/// The figure's size and line height per step.
fn figure(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (TEXT_TITLE, LEADING_TITLE),
        Size::Default => (TEXT_HEADING, LEADING_HEADING),
        Size::Large => (TEXT_DISPLAY, LEADING_DISPLAY),
    }
}

/// No frame: the name, the figure and the change aligned on one edge; a rise carries the accent, a fall or no change is dimmed.
#[component]
pub fn StatCard(props: StatCardProps) -> impl IntoElement {
    let inline = props.variant.get_untracked() == StatCardVariant::Inline;
    let number = text(props.value)
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .font_weight(WEIGHT_VALUE)
        .text_size(move || figure(props.size.get()).0)
        .line_height(move || figure(props.size.get()).1)
        .text_color(move || theme().foreground);
    let change = when(
        move || props.delta.with(|d| !d.is_empty()),
        move || {
            value(props.delta).text_color(move || {
                if props.delta.with(|d| falls(d) || flat(d)) {
                    theme().muted_foreground
                } else {
                    theme().primary
                }
            })
        },
    );
    let face = if inline {
        view()
            .flex_row()
            .items_baseline()
            .gap(SPACE)
            .child(label(props.label).flex_1())
            .child(number)
            .child(change)
    } else {
        view()
            .flex_col()
            .gap(px(4.0))
            .child(label(props.label))
            .child(number)
            .child(change)
    };
    face.role(AccessibilityRole::Text)
        .label(move || spoken(&props.label.get(), &props.value.get(), &props.delta.get()))
}

/// Metrics side by side on a desktop, two to a row on a phone; space, not rules, between them.
#[component]
pub fn KpiStrip(props: KpiStripProps) -> impl IntoElement {
    let desktop = is_desktop();
    let cell = move |_: ReadSignal<usize>, at: ReadSignal<usize>| {
        let item = move || {
            props
                .items
                .with(|i| i.get(at.get()).cloned().unwrap_or_default())
        };
        let card = stat_card()
            .label(move || item().label)
            .value(move || item().value)
            .delta(move || item().delta)
            .size(props.size);
        if desktop {
            view().flex_1().min_w(px(0.0)).child(card)
        } else {
            view()
                .w(Length::Definite(relative(0.5)))
                .pb(SPACE)
                .child(card)
        }
    };
    view()
        .flex_row()
        .flex_wrap()
        .gap(if desktop { SPACE_LARGE } else { px(0.0) })
        .py(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(
            move || (0..props.items.with(|i| i.len())).collect::<Vec<_>>(),
            |i| *i,
            cell,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minus_sign_marks_a_fall() {
        assert!(falls("-3"));
        assert!(falls("−3%"));
        assert!(!falls("+3"));
        assert!(!falls("0"));
        assert!(!falls("-0%"));
        assert!(flat("0") && flat("−0.0%") && flat("+0"));
        assert!(!flat("+3") && !flat("-0.5") && !flat("n/a"));
    }

    #[test]
    fn the_spoken_metric_names_the_direction() {
        assert_eq!(
            spoken("Plays", "1,204", "-12").as_str(),
            format!("Plays, 1,204, {}", copy::STAT_DOWN.replace("{n}", "-12"))
        );
        assert_eq!(spoken("Plays", "1,204", ""), "Plays, 1,204");
    }
}
