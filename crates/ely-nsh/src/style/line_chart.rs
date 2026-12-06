//! LineChart: series over categories as 2pt lines on a ruled ground; AreaChart fills under each line with the muted ground; BarChart sets square bars side by side in each category's band and StackedBarChart piles them.

use std::rc::Rc;

use nsh_base::{
    plot::{
        AxisPlacement, BandScale, Curve, PlotAccessibilityValue, Scale, area, bar, grid, line, plot,
    },
    theme,
};
use nsh_core::{
    element::{RowAccessor, Rows, StyleRefinement},
    prelude::*,
};

use super::{
    chart::{
        BOTTOM_ROOM, ChartSeries, TICKS, axis, empty, frame, hover_to, ink, notice, plot_height,
        plot_motion, stage, value_axis, value_room,
    },
    tokens::{LINE, Size},
};
use crate::{
    alias,
    headless::chart::{Layout, check, extent, extent_with_zero, nice, row},
};

/// The look of a [`LineChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LineChartVariant {
    /// Lines only.
    #[default]
    Line,
    /// Each line over a muted area down to zero.
    Area,
    /// One square bar per series, side by side in each category's band.
    Bars,
    /// The series piled into one bar per category.
    Stacked,
}

/// The props of [`LineChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LineChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The categories along the bottom, in order.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The series, each one value per category; the first takes the accent.
    #[prop(default)]
    pub series: Prop<Vec<ChartSeries>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<LineChartVariant>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`LineChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LineChartEvent {
    /// The pointer or the keys came to another category: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// The value axis for `series`: down to zero, and for a stack up to the tallest pile.
pub fn bar_domain(series: &[ChartSeries], stacked: bool) -> [f64; 2] {
    if !stacked {
        return extent_with_zero(series.iter().flat_map(|s| &s.values));
    }
    let n = series.first().map_or(0, |s| s.values.len());
    let sums: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            series.iter().fold((0.0, 0.0), |(lo, hi), s| {
                let v = s.values[i];
                if v < 0.0 { (lo + v, hi) } else { (lo, hi + v) }
            })
        })
        .collect();
    let lo = sums.iter().map(|p| p.0).fold(0.0, f64::min);
    let hi = sums.iter().map(|p| p.1).fold(0.0, f64::max);
    [lo, hi]
}

/// One band per category: bars at most 48pt wide, gaps between bands and between grouped bars.
pub fn bands() -> BandScale {
    let mut b = BandScale::default();
    b.padding_inner = Percentage(0.4);
    b.padding_outer = Percentage(0.2);
    b.max_band_width = Some(px(48.0));
    b.group_padding = Percentage(0.1);
    b
}

/// The series' values as plot rows: field `s<i>` holds series `i`, `p<i>` its part above zero, `n<i>` its part below, and `down` takes a stack back from the top of the positive parts to zero.
pub fn series_rows(categories: usize, series: &[ChartSeries]) -> Rows {
    let part = |v: &[f64], up: bool| -> Vec<f64> {
        v.iter()
            .map(|x| if up { x.max(0.0) } else { x.min(0.0) })
            .collect()
    };
    let down: Vec<f64> = (0..categories)
        .map(|c| -series.iter().map(|s| s.values[c].max(0.0)).sum::<f64>())
        .collect();
    Rows::from_columns(
        categories,
        series
            .iter()
            .enumerate()
            .flat_map(|(i, s)| {
                [
                    (SharedString::from(format!("s{i}")), s.values.clone()),
                    (SharedString::from(format!("p{i}")), part(&s.values, true)),
                    (SharedString::from(format!("n{i}")), part(&s.values, false)),
                ]
            })
            .chain([(SharedString::from("down"), down)]),
    )
}

/// The checked series as (name, values) pairs.
pub fn named(series: &[ChartSeries]) -> Vec<(&str, &[f64])> {
    series
        .iter()
        .map(|s| (s.name.as_str(), s.values.as_slice()))
        .collect()
}

/// The 1pt cross line over the category under the pointer.
pub fn cross_line(s: StyleRefinement) -> StyleRefinement {
    s.w(LINE).bg(move || theme().foreground)
}

/// The hover's dot on each line: the ground with a 1pt foreground ring.
pub fn hover_dot(s: StyleRefinement) -> StyleRefinement {
    s.w(px(8.0))
        .h(px(8.0))
        .rounded_full()
        .border(LINE)
        .border_color(move || theme().foreground)
        .bg(move || theme().background)
}

/// NSH's plot with a ruled ground, mono axes and one 2pt line per series; the keys and the pointer step through the categories and the readout names the row.
#[component]
pub fn LineChart(props: LineChartProps, cx: Scope<LineChartEvent>) -> impl IntoElement {
    let look = props.variant.get_untracked();
    let filled = look == LineChartVariant::Area;
    let barred = matches!(look, LineChartVariant::Bars | LineChartVariant::Stacked);
    let stacked = look == LineChartVariant::Stacked;
    let hovered = signal(None::<u32>);
    let count = move || props.categories.with(|c| c.len());
    let checked = computed(move || {
        let out = props.series.with(|s| check(count(), &named(s)));
        if let Err(e) = &out {
            log::error!("LineChart: {e}");
        }
        out
    });
    // What the plot is made of: an error, nothing, or this many series; the values move in place.
    let shape = computed(move || match checked.get() {
        Err(e) => Err(e),
        Ok(()) if count() == 0 => Ok(0),
        Ok(()) => Ok(props.series.with(|s| s.len())),
    });
    let readout = move || -> SharedString {
        match (hovered.get(), checked.with(|c| c.is_ok())) {
            (Some(i), true) => props.categories.with(|c| {
                props.series.with(|s| {
                    row(
                        c.get(i as usize).map_or("", |c| c.as_str()),
                        &named(s),
                        i as usize,
                    )
                    .into()
                })
            }),
            _ => SharedString::default(),
        }
    };
    // The value axis: bars from zero up to the tallest pile, areas from zero, lines their extent; in nice steps.
    let scale = computed(move || {
        let domain = props.series.with(|s| {
            if barred {
                bar_domain(s, stacked)
            } else if filled {
                extent_with_zero(s.iter().flat_map(|s| &s.values))
            } else {
                extent(s.iter().flat_map(|s| &s.values))
            }
        });
        nice(domain, TICKS)
    });
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(LineChartEvent::Hover(index));
    };
    let chart = move || -> AnyElement {
        let k = match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(0) => return empty().into_element(),
            Ok(k) => k,
        };
        let fills = (0..k).filter(|_| filled).map(|i| {
            area()
                .y1(RowAccessor::key(format!("s{i}")))
                .curve(Curve::Linear)
                .fill_color(move || theme().muted)
                .into_element()
        });
        // NSH piles a stack's bars in order whatever their sign: positive parts up from zero, an unpainted bar back to zero, then the negative parts down.
        let pile = |key: String, ink: Rc<dyn Fn() -> AdaptiveColor>| {
            bar()
                .value(RowAccessor::key(key))
                .stack(stacked.then(|| SharedString::from("all")))
                .fill_color(move || ink())
                .into_element()
        };
        let bars: Vec<AnyElement> = match (barred, stacked) {
            (false, _) => Vec::new(),
            (true, false) => (0..k)
                .map(|i| pile(format!("s{i}"), Rc::new(move || ink(i))))
                .collect(),
            (true, true) => (0..k)
                .map(|i| pile(format!("p{i}"), Rc::new(move || ink(i))))
                .chain([pile(
                    "down".into(),
                    Rc::new(|| AdaptiveColor::from(Hsla::transparent_black())),
                )])
                .chain((0..k).map(|i| pile(format!("n{i}"), Rc::new(move || ink(i)))))
                .collect(),
        };
        let strokes = (0..k).filter(|_| !barred).map(|i| {
            line()
                .y(RowAccessor::key(format!("s{i}")))
                .curve(Curve::Linear)
                .stroke_color(move || ink(i))
                .stroke_width(px(2.0))
                .into_element()
        });
        let marks: Vec<AnyElement> = fills.chain(bars).chain(strokes).collect();
        let plot = plot()
            .data(move || props.series.with(|s| series_rows(count(), s)))
            .x_scale(if barred {
                Scale::Band(bands())
            } else {
                Scale::Point { reverse: false }
            })
            .y_scale(move || Scale::Linear {
                domain: Some(scale.with(|s| s.0)),
                reverse: false,
            })
            .w_full()
            .h(move || plot_height(props.size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .cross_line_style(cross_line)
            .dot_style(move |st| if barred { st } else { hover_dot(st) })
            .on_hover_change(hover_to(pick_one))
            .child(
                grid()
                    .stroke_color(move || theme().border)
                    .stroke_width(LINE),
            )
            .children(marks)
            .child(axis(AxisPlacement::Bottom, Some(props.categories)))
            .child(value_axis(scale));
        stage(
            plot,
            hovered,
            move || (value_room(scale), BOTTOM_ROOM),
            move || {
                if barred {
                    Layout::Bands(count())
                } else {
                    Layout::Points(count())
                }
            },
            readout,
            pick_one,
        )
        .into_element()
    };
    frame(props.label, readout, dynamic(chart))
}

alias!(
    LineChart,
    LineChartVariant::Area,
    #[doc = "Each series as a line over a muted area down to zero."]
    AreaChart
);
alias!(
    LineChart,
    LineChartVariant::Bars,
    #[doc = "One square bar per series, side by side in each category's band."]
    BarChart
);
alias!(
    LineChart,
    LineChartVariant::Stacked,
    #[doc = "The series piled into one bar per category."]
    StackedBarChart
);

#[cfg(test)]
mod tests {
    use super::*;

    fn s(values: &[f64]) -> ChartSeries {
        ChartSeries {
            name: "s".into(),
            values: values.to_vec(),
        }
    }

    #[test]
    fn a_stack_reaches_its_tallest_pile_and_its_deepest_drop() {
        let series = [s(&[2.0, 5.0]), s(&[3.0, -4.0])];
        assert_eq!(bar_domain(&series, true), [-4.0, 5.0]);
        assert_eq!(bar_domain(&series, false), [-4.0, 5.0]);
        let up = [s(&[2.0, 1.0]), s(&[3.0, 1.0])];
        assert_eq!(bar_domain(&up, true), [0.0, 5.0]);
        assert_eq!(bar_domain(&up, false), [0.0, 3.0]);
    }
}
