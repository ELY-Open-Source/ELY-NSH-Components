//! ScatterChart: points placed by two numbers as accent dots on a ruled ground; BubbleChart sizes each as a ring by a third.

use nsh_base::{
    plot::{AxisPlacement, DotRadius, PlotAccessibilityValue, RadiusScale, Scale, dot, grid, plot},
    theme,
};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::{
    chart::{
        BOTTOM_ROOM, TICKS, axis, empty, frame, hover_to, notice, plot_height, plot_motion, stage,
        value_axis, value_room,
    },
    line_chart::hover_dot,
    tokens::{LINE, SPACE_SMALL, Size},
    typography::label,
};
use crate::{
    alias, copy,
    headless::chart::{Layout, extent, nice, number},
};

/// One point: where it sits, and for a bubble its size.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ChartPoint {
    /// Its place along the bottom axis.
    pub x: f64,
    /// Its place up the left axis.
    pub y: f64,
    /// A bubble's size; a scatter ignores it.
    #[prop(default)]
    pub size: f64,
}

/// The look of a [`ScatterChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScatterChartVariant {
    /// Dots of one size.
    #[default]
    Scatter,
    /// Rings sized by each point's `size`.
    Bubble,
}

/// The props of [`ScatterChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScatterChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The points.
    #[prop(default)]
    pub points: Prop<Vec<ChartPoint>>,
    /// What the bottom axis measures, under its right end.
    #[prop(default)]
    pub x_label: Prop<SharedString>,
    /// What the left axis measures, above its top.
    #[prop(default)]
    pub y_label: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<ScatterChartVariant>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`ScatterChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScatterChartEvent {
    /// The pointer or the keys came to another point: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// Why `points` cannot be drawn: numbers that are not finite (a scatter ignores sizes).
pub fn check_points(points: &[ChartPoint], sized: bool) -> Result<(), String> {
    let bad = points
        .iter()
        .flat_map(|p| [p.x, p.y].into_iter().chain(sized.then_some(p.size)))
        .filter(|v| !v.is_finite())
        .count();
    match bad {
        0 => Ok(()),
        n => Err(copy::CHART_NOT_NUMBER.replace("{n}", &n.to_string())),
    }
}

/// What screen readers and the readout give for point `i`.
pub fn point_text(points: &[ChartPoint], i: usize, sized: bool) -> String {
    points.get(i).map_or_else(String::new, |p| {
        let text = if sized {
            copy::BUBBLE_POINT.replace("{size}", &number(p.size))
        } else {
            copy::SCATTER_POINT.to_owned()
        };
        text.replace("{x}", &number(p.x))
            .replace("{y}", &number(p.y))
    })
}

/// NSH's plot with two linear axes and a dot per point: solid 4pt accent dots, or 1pt accent rings from 4 to 20pt across the sizes; keys and pointer step through the points.
#[component]
pub fn ScatterChart(props: ScatterChartProps, cx: Scope<ScatterChartEvent>) -> impl IntoElement {
    let sized = props.variant.get_untracked() == ScatterChartVariant::Bubble;
    let hovered = signal(None::<u32>);
    let checked = computed(move || {
        let out = props.points.with(|p| check_points(p, sized));
        if let Err(e) = &out {
            log::error!("ScatterChart: {e}");
        }
        out
    });
    let readout = move || -> SharedString {
        match (hovered.get(), checked.with(|c| c.is_ok())) {
            (Some(i), true) => props
                .points
                .with(|p| point_text(p, i as usize, sized))
                .into(),
            _ => SharedString::default(),
        }
    };
    // What the plot is made of: an error, nothing, or points; the values move in place.
    let shape = computed(move || match checked.get() {
        Err(e) => Err(e),
        Ok(()) => Ok(props.points.with(|p| !p.is_empty())),
    });
    // Both axes in nice steps over the points' extents.
    let xs = computed(move || {
        props
            .points
            .with(|p| nice(extent(p.iter().map(|p| &p.x)), TICKS))
    });
    let ys = computed(move || {
        props
            .points
            .with(|p| nice(extent(p.iter().map(|p| &p.y)), TICKS))
    });
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(ScatterChartEvent::Hover(index));
    };
    let chart = move || -> AnyElement {
        match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(false) => return empty().into_element(),
            Ok(true) => {}
        }
        let rows = move || {
            props.points.with(|points| {
                Rows::from_columns(
                    points.len(),
                    [
                        (
                            SharedString::from("x"),
                            points.iter().map(|p| p.x).collect(),
                        ),
                        (
                            SharedString::from("y"),
                            points.iter().map(|p| p.y).collect(),
                        ),
                        (
                            SharedString::from("r"),
                            points.iter().map(|p| p.size).collect(),
                        ),
                    ],
                )
            })
        };
        let marks = if sized {
            dot()
                .value(RowAccessor::key("y"))
                .r(DotRadius::Row(RowAccessor::key("r")))
                .r_scale(RadiusScale::new(px(4.0), px(20.0)))
                .fill_color(move || theme().background)
                .stroke_color(move || theme().primary)
                .stroke_width(LINE)
        } else {
            dot()
                .value(RowAccessor::key("y"))
                .r(DotRadius::Points(px(4.0)))
                .fill_color(move || theme().primary)
        };
        let plot = plot()
            .data(rows)
            .x(RowAccessor::key("x"))
            .x_scale(move || Scale::Linear {
                domain: Some(xs.with(|s| s.0)),
                reverse: false,
            })
            .y_scale(move || Scale::Linear {
                domain: Some(ys.with(|s| s.0)),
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
            .dot_style(hover_dot)
            .on_hover_change(hover_to(pick_one))
            .child(
                grid()
                    .stroke_color(move || theme().border)
                    .stroke_width(LINE),
            )
            .child(marks)
            .child(
                axis(AxisPlacement::Bottom, None)
                    .tick_values(move || Some(xs.with(|s| s.1.clone()))),
            )
            .child(value_axis(ys));
        view()
            .flex_col()
            .gap(SPACE_SMALL)
            .w_full()
            .child(label(props.y_label).accessibility_elements_hidden(true))
            .child(stage(
                plot,
                hovered,
                move || (value_room(ys), BOTTOM_ROOM),
                move || Layout::Scatter {
                    points: props
                        .points
                        .with(|p| p.iter().map(|p| (p.x, p.y)).collect()),
                    x: xs.with(|s| s.0),
                    y: ys.with(|s| s.0),
                },
                readout,
                pick_one,
            ))
            .child(
                view()
                    .flex_row()
                    .justify_end()
                    .accessibility_elements_hidden(true)
                    .child(label(props.x_label)),
            )
            .into_element()
    };
    frame(props.label, readout, dynamic(chart))
}

alias!(
    ScatterChart,
    ScatterChartVariant::Bubble,
    #[doc = "Points as rings sized by a third number."]
    BubbleChart
);

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64, size: f64) -> ChartPoint {
        ChartPoint { x, y, size }
    }

    #[test]
    fn a_scatter_ignores_sizes_a_bubble_checks_them() {
        let points = [p(1.0, 2.0, f64::NAN)];
        assert!(check_points(&points, false).is_ok());
        assert!(check_points(&points, true).is_err());
        assert!(check_points(&[p(f64::INFINITY, 0.0, 0.0)], false).is_err());
    }

    #[test]
    fn a_point_reads_its_numbers() {
        let points = [p(120.0, -8.5, 240.0)];
        assert_eq!(point_text(&points, 0, false), "x 120, y −8.5");
        assert!(point_text(&points, 0, true).ends_with("240"));
    }
}
