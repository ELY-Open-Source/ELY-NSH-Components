//! PieChart: shares of a whole as slices with gaps between them, each named outside its edge; DonutChart cuts the middle out and prints the total there.

use nsh_base::{
    plot::{PieLabelStyle, PlotAccessibilityValue, SliceClass, pie, plot},
    theme,
};
use nsh_core::{
    element::{RowAccessor, RowText, Rows, Style, StyleRefinement},
    prelude::*,
};

use super::{
    chart::{empty, frame, hover_to, notice, plot_height, plot_motion, stage},
    tokens::{FONT_SANS, Size, TEXT_HEADING, TEXT_LABEL, WEIGHT_LABEL},
    typography::value,
};
use crate::{
    alias, copy,
    headless::chart::{Layout, number, share_of, shares},
};

/// One slice: what it is and how much of the whole.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ChartSlice {
    /// What the slice is.
    pub name: SharedString,
    /// Its amount, zero or more.
    pub value: f64,
}

/// The look of a [`PieChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PieChartVariant {
    /// Full slices.
    #[default]
    Pie,
    /// A ring, the total in its middle.
    Donut,
}

/// The props of [`PieChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PieChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The slices, in order clockwise from 12 o'clock; the first takes the accent.
    #[prop(default)]
    pub slices: Prop<Vec<ChartSlice>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<PieChartVariant>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`PieChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PieChartEvent {
    /// The pointer or the keys came to another slice: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// Why `slices` cannot be drawn: a value that is not a number, or one below zero.
pub fn check_slices(slices: &[ChartSlice]) -> Result<(), String> {
    let bad = slices.iter().filter(|s| !s.value.is_finite()).count();
    if bad > 0 {
        return Err(copy::CHART_NOT_NUMBER.replace("{n}", &bad.to_string()));
    }
    match slices.iter().find(|s| s.value < 0.0) {
        Some(s) => Err(copy::PIE_NEGATIVE.replace("{name}", &s.name)),
        None => Ok(()),
    }
}

/// The fill class of slice `i` of `n`: accent, foreground, muted foreground around, the last never the accent beside the first.
pub fn slice_class(i: usize, n: usize) -> &'static str {
    let k = if n > 1 && i == n - 1 && i.is_multiple_of(3) {
        1
    } else {
        i % 3
    };
    ["fill-primary", "fill-foreground", "fill-muted-foreground"][k]
}

/// The fill class of each slice: the drawn ones (above zero) take [`slice_class`] in their own order, so drawn neighbours never share an ink.
pub fn slice_classes(slices: &[ChartSlice]) -> Vec<&'static str> {
    let drawn = slices.iter().filter(|s| s.value > 0.0).count();
    let mut k = 0;
    slices
        .iter()
        .map(|s| {
            let class = slice_class(k, drawn.max(1));
            if s.value > 0.0 {
                k += 1;
            }
            class
        })
        .collect()
}

/// What screen readers and the readout give for slice `i`: its name, amount and share.
pub fn slice_text(slices: &[ChartSlice], i: usize) -> String {
    let values: Vec<f64> = slices.iter().map(|s| s.value).collect();
    slices.get(i).map_or_else(String::new, |s| {
        copy::PIE_SLICE
            .replace("{name}", &s.name)
            .replace("{value}", &number(s.value))
            .replace("{percent}", &share_of(&values, i))
    })
}

/// The slice names outside each edge: small uppercase sans in the foreground.
pub fn slice_label(s: StyleRefinement) -> StyleRefinement {
    s.font_family(FONT_SANS.family)
        .text_size(TEXT_LABEL)
        .font_weight(WEIGHT_LABEL)
        .uppercase()
        .text_color(move || theme().foreground)
}

/// The ring's outer radius, a share of half the plot's shorter side.
const OUTER: f32 = 0.72;
/// A donut's inner radius, the same way.
const INNER: f32 = 0.44;

/// NSH's pie with 0.02 rad gaps, each slice named outside its edge; keys and pointer step through the slices and the readout gives the one in hand.
#[component]
pub fn PieChart(props: PieChartProps, cx: Scope<PieChartEvent>) -> impl IntoElement {
    let donut = props.variant.get_untracked() == PieChartVariant::Donut;
    let inner = if donut { INNER } else { 0.0 };
    let hovered = signal(None::<u32>);
    let checked = computed(move || {
        let out = props.slices.with(|s| check_slices(s));
        if let Err(e) = &out {
            log::error!("PieChart: {e}");
        }
        out
    });
    // What the plot is made of: an error, nothing, or slices; the values move in place.
    let shape = computed(move || match checked.get() {
        Err(e) => Err(e),
        Ok(()) => Ok(props.slices.with(|s| s.iter().any(|s| s.value > 0.0))),
    });
    let readout = move || -> SharedString {
        match (hovered.get(), checked.with(|c| c.is_ok())) {
            (Some(i), true) => props.slices.with(|s| slice_text(s, i as usize)).into(),
            _ => SharedString::default(),
        }
    };
    let classes = computed(move || props.slices.with(|s| slice_classes(s)));
    let values = move || {
        props
            .slices
            .with(|s| s.iter().map(|s| s.value).collect::<Vec<f64>>())
    };
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(PieChartEvent::Hover(index));
    };
    let chart = move || -> AnyElement {
        match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(false) => return empty().into_element(),
            Ok(true) => {}
        }
        let height = move || plot_height(props.size.get());
        let marks = plot()
            .data(move || {
                let v = shares(&values());
                Rows::from_columns(v.len(), [(SharedString::from("v"), v)])
            })
            .w_full()
            .h(height)
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .on_hover_change(hover_to(pick_one))
            .child(
                pie()
                    .value(RowAccessor::key("v"))
                    .pad_angle(Radians(0.02))
                    .outer_radius(DefiniteLength::Fraction(Percentage(OUTER)))
                    .inner_radius(DefiniteLength::Fraction(Percentage(inner)))
                    .slice_class(SliceClass::from_fn(move |i| {
                        classes
                            .with_untracked(|c| c.get(i).copied().unwrap_or_default())
                            .into()
                    }))
                    .hover_lift(px(4.0))
                    .label(move || {
                        let names: Vec<SharedString> = props
                            .slices
                            .with(|s| s.iter().map(|s| s.name.clone()).collect());
                        RowText::from_fn(move |i| names.get(i).cloned().unwrap_or_default())
                    })
                    .label_style(PieLabelStyle::from(Style::from(slice_label(
                        StyleRefinement::default(),
                    ))))
                    .label_gap(px(12.0)),
            );
        let middle = donut.then(|| {
            view()
                .absolute()
                .inset_0()
                .flex_row()
                .items_center()
                .justify_center()
                .accessibility_elements_hidden(true)
                .child(
                    // A total past f64 prints nothing rather than `inf`; each slice still reads its own value.
                    value(move || {
                        let total: f64 = values().iter().sum();
                        SharedString::from(if total.is_finite() {
                            number(total)
                        } else {
                            String::new()
                        })
                    })
                    .text_size(TEXT_HEADING)
                    .text_color(move || theme().foreground),
                )
        });
        let body = view()
            .relative()
            .w_full()
            .h(height)
            .child(marks)
            .children(middle);
        stage(
            body,
            hovered,
            || (0.0, 0.0),
            move || Layout::Slices {
                values: values(),
                inner,
                outer: OUTER,
            },
            readout,
            pick_one,
        )
        .into_element()
    };
    frame(props.label, readout, dynamic(chart))
}

alias!(
    PieChart,
    PieChartVariant::Donut,
    #[doc = "A ring of shares, the total in its middle."]
    DonutChart
);

#[cfg(test)]
mod tests {
    use super::*;

    fn slice(name: &'static str, value: f64) -> ChartSlice {
        ChartSlice {
            name: name.into(),
            value,
        }
    }

    #[test]
    fn a_negative_or_missing_amount_is_an_error() {
        assert!(check_slices(&[slice("A", 1.0), slice("B", 0.0)]).is_ok());
        assert!(check_slices(&[slice("A", -1.0)]).unwrap_err().contains('A'));
        assert!(check_slices(&[slice("A", f64::NAN)]).is_err());
    }

    #[test]
    fn neighbours_never_share_an_ink_around_the_circle() {
        for n in 2..12 {
            for i in 0..n {
                assert_ne!(slice_class(i, n), slice_class((i + 1) % n, n), "{i} of {n}");
            }
        }
    }

    #[test]
    fn empty_slices_do_not_split_drawn_neighbours() {
        let s = [
            slice("A", 1.0),
            slice("B", 0.0),
            slice("C", 0.0),
            slice("D", 1.0),
            slice("E", 1.0),
        ];
        let c = slice_classes(&s);
        assert_ne!(c[0], c[3]);
        assert_ne!(c[3], c[4]);
        assert_ne!(c[4], c[0]);
    }

    #[test]
    fn a_slice_reads_its_share() {
        let s = [slice("Drums", 3.0), slice("Bass", 1.0)];
        assert!(slice_text(&s, 0).contains("75%"));
        assert!(slice_text(&s, 1).contains("Bass"));
    }
}
