//! Heatmap: a grid of square cells, rows by columns, each in one of four steps from the border gray to the accent by its value.

use std::sync::Arc;

use nsh_base::{
    plot::{
        AxisPlacement, BandScale, ColorScale, OrdinalScale, PlotAccessibilityValue, Scale, cell,
        plot,
    },
    theme,
};
use nsh_core::{
    element::{RowText, Rows},
    prelude::*,
};

use super::{
    chart::{BOTTOM_ROOM, axis, empty, frame, hover_to, notice, plot_height, plot_motion, stage},
    resolve,
    tokens::Size,
};
use crate::{
    copy,
    headless::chart::{Layout, label_room, number},
};

/// The props of [`Heatmap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HeatmapProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The rows down the left, top first.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// The columns along the bottom, left first.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// One value per cell, row by row: rows × columns of them.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`Heatmap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeatmapEvent {
    /// The pointer or the keys came to another cell: its index row by row, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// Why `values` cannot fill `rows` by `columns`: another count, or values that are not finite.
pub fn check_grid(rows: usize, columns: usize, values: &[f64]) -> Result<(), String> {
    if values.len() != rows * columns {
        return Err(copy::HEATMAP_MISMATCH
            .replace("{rows}", &rows.to_string())
            .replace("{columns}", &columns.to_string()));
    }
    match values.iter().filter(|v| !v.is_finite()).count() {
        0 => Ok(()),
        n => Err(copy::CHART_NOT_NUMBER.replace("{n}", &n.to_string())),
    }
}

/// The step, 0 to 3, of `v` between `lo` and `hi`: four equal parts, the top one the accent's.
pub fn step(v: f64, lo: f64, hi: f64) -> usize {
    if hi <= lo {
        return 3;
    }
    (((v - lo) / (hi - lo) * 4.0).floor() as usize).min(3)
}

/// The four steps' colors: the border gray, the muted foreground, the foreground, the accent; each holds 3:1 on the ground.
pub fn steps() -> ColorScale {
    let t = theme();
    ColorScale::Ordinal(OrdinalScale::new(
        ["0", "1", "2", "3"],
        [
            resolve(t.border),
            resolve(t.muted_foreground),
            resolve(t.foreground),
            resolve(t.primary),
        ],
    ))
}

/// What screen readers and the readout give for cell `i`.
pub fn cell_text(
    rows: &[SharedString],
    columns: &[SharedString],
    values: &[f64],
    i: usize,
) -> String {
    let c = columns.len().max(1);
    match (rows.get(i / c), columns.get(i % c), values.get(i)) {
        (Some(r), Some(col), Some(v)) => copy::HEATMAP_CELL
            .replace("{row}", r)
            .replace("{column}", col)
            .replace("{value}", &number(*v)),
        _ => String::new(),
    }
}

/// NSH's plot with band axes and one square cell per value, 1pt apart, its step's color from the theme; keys and pointer step through the cells.
#[component]
pub fn Heatmap(props: HeatmapProps, cx: Scope<HeatmapEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let size = move || {
        (
            props.rows.with(|r| r.len()),
            props.columns.with(|c| c.len()),
        )
    };
    let checked = computed(move || {
        let (rows, columns) = size();
        let out = props.values.with(|v| check_grid(rows, columns, v));
        if let Err(e) = &out {
            log::error!("Heatmap: {e}");
        }
        out
    });
    // What the plot is made of: an error, nothing, or a grid; the values move in place.
    let shape = computed(move || match checked.get() {
        Err(e) => Err(e),
        Ok(()) => Ok(props.values.with(|v| !v.is_empty())),
    });
    let readout = move || -> SharedString {
        match (hovered.get(), checked.with(|c| c.is_ok())) {
            (Some(i), true) => props.rows.with(|r| {
                props
                    .columns
                    .with(|c| props.values.with(|v| cell_text(r, c, v, i as usize)))
            }),
            _ => String::new(),
        }
        .into()
    };
    // Each value's step; bands are keyed by place, so repeated names keep their own cells.
    let steps_of = computed(move || {
        props.values.with(|values| {
            let lo = values.iter().copied().fold(f64::INFINITY, f64::min);
            let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            values
                .iter()
                .map(|v| SharedString::from(step(*v, lo, hi).to_string()))
                .collect::<Vec<_>>()
        })
    });
    let band = |n: usize| {
        let mut b = BandScale::default();
        b.domain = Some(Arc::from(
            (0..n)
                .map(|i| SharedString::from(i.to_string()))
                .collect::<Vec<_>>(),
        ));
        b.padding_inner = Percentage(0.06);
        b
    };
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(HeatmapEvent::Hover(index));
    };
    let chart = move || -> AnyElement {
        match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(false) => return empty().into_element(),
            Ok(true) => {}
        }
        let columns = move || props.columns.with(|c| c.len()).max(1);
        let plot = plot()
            .data(move || {
                let v = props.values.get();
                Rows::from_columns(v.len(), [(SharedString::from("v"), v)])
            })
            .x_scale(move || Scale::Band(band(size().1)))
            .y_scale(move || Scale::Band(band(size().0)))
            .color_scale(steps)
            .w_full()
            .h(move || plot_height(props.size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .on_hover_change(hover_to(pick_one))
            .child(
                cell()
                    .x(RowText::from_fn(move |i| {
                        (i % columns()).to_string().into()
                    }))
                    .y(RowText::from_fn(move |i| {
                        (i / columns()).to_string().into()
                    }))
                    .color(RowText::from_fn(move |i| {
                        steps_of.with_untracked(|s| s.get(i).cloned().unwrap_or_default())
                    }))
                    .hover_cell_style(|s| {
                        s.border(px(2.0)).border_color(move || theme().background)
                    }),
            )
            .child(axis(AxisPlacement::Bottom, Some(props.columns)))
            .child(axis(AxisPlacement::Left, Some(props.rows)));
        stage(
            plot,
            hovered,
            move || (props.rows.with(|r| label_room(r.iter())), BOTTOM_ROOM),
            move || {
                let (rows, columns) = size();
                Layout::Grid { rows, columns }
            },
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
    fn values_must_fill_the_grid() {
        assert!(check_grid(2, 3, &[0.0; 6]).is_ok());
        assert!(check_grid(2, 3, &[0.0; 5]).unwrap_err().contains('2'));
        assert!(check_grid(1, 1, &[f64::NAN]).is_err());
    }

    #[test]
    fn steps_split_the_range_in_four_the_top_taking_the_accent() {
        assert_eq!(step(0.0, 0.0, 8.0), 0);
        assert_eq!(step(2.0, 0.0, 8.0), 1);
        assert_eq!(step(5.0, 0.0, 8.0), 2);
        assert_eq!(step(8.0, 0.0, 8.0), 3);
        assert_eq!(step(4.0, 4.0, 4.0), 3);
    }

    #[test]
    fn a_cell_reads_its_row_column_and_value() {
        let (r, c): (Vec<SharedString>, Vec<SharedString>) = (
            vec!["Mon".into(), "Tue".into()],
            vec!["9".into(), "10".into()],
        );
        assert_eq!(cell_text(&r, &c, &[1.0, 2.0, 3.0, 4.0], 3), "Tue, 10: 4");
    }
}
