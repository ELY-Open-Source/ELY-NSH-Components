//! RadarChart: series over named axes as closed lines on polygon rings and spokes, each axis named past its spoke's end.

use std::f32::consts::TAU;

use nsh_base::{
    plot::{PlotAccessibilityValue, Scale, plot, radial_grid, radial_line},
    theme,
};
use nsh_core::{
    element::{RowAccessor, is_desktop},
    prelude::*,
};

use super::{
    chart::{ChartSeries, empty, frame, hover_to, ink, notice, plot_height, plot_motion, stage},
    line_chart::{hover_dot, named, series_rows},
    tokens::{LINE, Size},
    typography::label,
};
use crate::headless::chart::{Layout, check, extent_with_zero, row};

/// The props of [`RadarChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct RadarChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The axes, clockwise from 12 o'clock.
    #[prop(default)]
    pub axes: Prop<Vec<SharedString>>,
    /// The series, each one value per axis; the first takes the accent.
    #[prop(default)]
    pub series: Prop<Vec<ChartSeries>>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`RadarChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadarChartEvent {
    /// The pointer or the keys came to another axis: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// The share of the plot's half side the values reach; the names sit 16pt past it.
const OUTER: f32 = 0.72;
/// The width kept for each axis name, centered on its place.
const NAME_WIDTH: f32 = 72.0;
/// The room on each side of the square plot for the names left and right.
const SIDE: f32 = 40.0;
/// The room above and below it for the names at the top and bottom.
const ROOM: f32 = 16.0;

/// Where axis `i` of `n` names itself in a square plot of side `s` placed `SIDE` in and `ROOM` down: the center of its name.
pub fn name_place(i: usize, n: usize, s: f32) -> (f32, f32) {
    let angle = TAU * i as f32 / n.max(1) as f32;
    let r = s / 2.0 * OUTER + 16.0;
    (
        SIDE + s / 2.0 + r * angle.sin(),
        ROOM + s / 2.0 - r * angle.cos(),
    )
}

/// The size a radar draws at: off desktop Large stays Default, so its names fit a 320pt screen.
pub fn radar_size(size: Size, desktop: bool) -> Size {
    match (size, desktop) {
        (Size::Large, false) => Size::Default,
        (s, _) => s,
    }
}

/// NSH's plot with a radial grid of four polygon rings and a spoke per axis, one closed line with dots per series; keys and pointer step through the axes.
#[component]
pub fn RadarChart(props: RadarChartProps, cx: Scope<RadarChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let checked = computed(move || {
        let out = props
            .series
            .with(|s| check(props.axes.with(|a| a.len()), &named(s)));
        if let Err(e) = &out {
            log::error!("RadarChart: {e}");
        }
        out
    });
    let readout = move || -> SharedString {
        match (hovered.get(), checked.with(|c| c.is_ok())) {
            (Some(i), true) => props.axes.with(|a| {
                props.series.with(|s| {
                    row(
                        a.get(i as usize).map_or("", |a| a.as_str()),
                        &named(s),
                        i as usize,
                    )
                    .into()
                })
            }),
            _ => SharedString::default(),
        }
    };
    // What the plot is made of: an error, nothing, or this many axes and series at a size; the values move in place.
    let shape = computed(move || match checked.get() {
        Err(e) => Err(e),
        Ok(()) => Ok((
            props.axes.with(|a| a.len()),
            props.series.with(|s| s.len()),
            plot_height(radar_size(props.size.get(), is_desktop())).0,
        )),
    });
    let domain = move || {
        props
            .series
            .with(|s| extent_with_zero(s.iter().flat_map(|s| &s.values)))
    };
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(RadarChartEvent::Hover(index));
    };
    let chart = move || -> AnyElement {
        let (n, k, s) = match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok((0, _, _)) | Ok((_, 0, _)) => return empty().into_element(),
            Ok(shape) => shape,
        };
        let outer = DefiniteLength::Fraction(Percentage(OUTER));
        let lines: Vec<AnyElement> = (0..k)
            .map(|i| {
                radial_line()
                    .radius(RowAccessor::key(format!("s{i}")))
                    .outer_radius(outer)
                    .closed(true)
                    .dot(true)
                    .dot_style(move |st| st.w(px(4.0)).h(px(4.0)).rounded_full().bg(move || ink(i)))
                    .stroke_color(move || ink(i))
                    .stroke_width(px(if i == 0 { 2.0 } else { 1.0 }))
                    .into_element()
            })
            .collect();
        let marks = plot()
            .data(move || props.series.with(|series| series_rows(n, series)))
            .y_scale(move || Scale::Linear {
                domain: Some(domain()),
                reverse: false,
            })
            .absolute()
            .left(px(SIDE))
            .top(px(ROOM))
            .w(px(s))
            .h(px(s))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .dot_style(hover_dot)
            .on_hover_change(hover_to(pick_one))
            .child(
                radial_grid()
                    .rings(move || {
                        let [lo, hi] = domain();
                        (1..=4)
                            .map(|k| lo + (hi - lo) * k as f64 / 4.0)
                            .collect::<Vec<f64>>()
                    })
                    .spokes(true)
                    .outer_radius(outer)
                    .stroke_color(move || theme().border)
                    .stroke_width(LINE),
            )
            .children(lines);
        let names = (0..n).map(|i| {
            let (x, y) = name_place(i, n, s);
            view()
                .absolute()
                .left(px(x - NAME_WIDTH / 2.0))
                .top(px(y - 8.0))
                .w(px(NAME_WIDTH))
                .h(px(16.0))
                .flex_row()
                .justify_center()
                .items_center()
                .accessibility_elements_hidden(true)
                .child(
                    label(move || props.axes.with(|a| a.get(i).cloned().unwrap_or_default()))
                        .number_of_lines(1u32),
                )
        });
        let body = view()
            .relative()
            .self_center()
            .w(px(s + 2.0 * SIDE))
            .h(px(s + 2.0 * ROOM))
            .child(marks)
            .children(names);
        stage(
            body,
            hovered,
            || (0.0, 0.0),
            move || Layout::Spokes(n),
            readout,
            pick_one,
        )
        .into_element()
    };
    frame(props.label, readout, dynamic(chart))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_radar_fits_320pt() {
        let s = plot_height(radar_size(Size::Large, false)).0;
        assert!(s + 2.0 * SIDE <= 320.0);
        assert_eq!(radar_size(Size::Large, true), Size::Large);
    }

    #[test]
    fn names_sit_around_the_plot_inside_its_room() {
        let s = 160.0;
        let (x0, y0) = name_place(0, 6, s);
        assert!((x0 - (SIDE + s / 2.0)).abs() < 0.01 && y0 < ROOM + 24.0);
        for i in 0..6 {
            let (x, y) = name_place(i, 6, s);
            assert!(
                x - NAME_WIDTH / 2.0 >= 0.0 && x + NAME_WIDTH / 2.0 <= s + 2.0 * SIDE,
                "{i}"
            );
            assert!(y - 8.0 >= 0.0 && y + 8.0 <= s + 2.0 * ROOM, "{i}");
        }
    }
}
