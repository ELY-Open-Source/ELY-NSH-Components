//! Sparkline: one 2pt accent line with no axes or grid, the last value as a dot, read aloud as first, last, lowest and highest.

use nsh_base::{
    plot::{Curve, DotRadius, PlotAccessibilityValue, Scale, dot, line, plot},
    theme,
};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::{
    chart::{notice, plot_motion},
    tokens::Size,
};
use crate::{
    copy,
    headless::chart::{extent, number},
};

/// The props of [`Sparkline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SparklineProps {
    /// What screen readers call it; nothing shows.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The values, oldest first.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Small, default or large height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// How tall the line runs per size step.
fn height(size: Size) -> Points {
    match size {
        Size::Small => px(16.0),
        Size::Default => px(24.0),
        Size::Large => px(40.0),
    }
}

/// The spoken summary of `v`; empty with no values.
pub fn summary(v: &[f64]) -> String {
    let (Some(first), Some(last)) = (v.first(), v.last()) else {
        return String::new();
    };
    // The values' own extremes; `extent` widens a flat line for drawing.
    let min = v.iter().copied().fold(f64::INFINITY, f64::min);
    let max = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    copy::SPARKLINE_SUMMARY
        .replace("{first}", &number(*first))
        .replace("{last}", &number(*last))
        .replace("{min}", &number(min))
        .replace("{max}", &number(max))
}

/// NSH's plot with only the line and the last value's dot; values that are not finite are an error and draw nothing.
#[component]
pub fn Sparkline(props: SparklineProps) -> impl IntoElement {
    let bad = computed(move || props.values.with(|v| crate::headless::chart::invalid(v)));
    effect(move || {
        if let Some(why) = bad.get() {
            log::error!("Sparkline: {why}");
        }
    });
    let n = move || props.values.with(|v| v.len());
    let rows = move || {
        props.values.with(|v| {
            let mut last = vec![f64::NAN; v.len()];
            if let Some(l) = last.last_mut() {
                *l = v[v.len() - 1];
            }
            Rows::from_columns(v.len(), [("v".into(), v.clone()), ("last".into(), last)])
        })
    };
    let spoken = move || -> SharedString {
        match bad.get() {
            None => props.values.with(|v| summary(v)).into(),
            Some(why) => why.into(),
        }
    };
    // The plot follows only whether there is a line; the values move in place.
    let drawn = computed(move || bad.with(Option::is_none) && n() > 0);
    let body = move || -> AnyElement {
        if bad.with(Option::is_some) {
            return notice(spoken()).into_element();
        }
        if !drawn.get() {
            return view().h(move || height(props.size.get())).into_element();
        }
        plot()
            .data(rows)
            .x_scale(Scale::Point { reverse: false })
            .y_scale(move || Scale::Linear {
                domain: Some(props.values.with(|v| extent(v))),
                reverse: false,
            })
            .w_full()
            .h(move || height(props.size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(spoken()),
                ..Default::default()
            })
            .child(
                line()
                    .y(RowAccessor::key("v"))
                    .curve(Curve::Linear)
                    .stroke_color(move || theme().primary)
                    .stroke_width(px(2.0)),
            )
            .child(
                dot()
                    .value(RowAccessor::key("last"))
                    .r(DotRadius::Points(px(3.0)))
                    .fill_color(move || theme().primary),
            )
            .into_element()
    };
    view().w_full().min_w(px(64.0)).child(dynamic(body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_line_reads_its_own_value() {
        assert_eq!(summary(&[5.0, 5.0, 5.0]), "First 5, last 5, min 5, max 5");
    }

    #[test]
    fn the_summary_names_the_ends_and_the_extremes() {
        assert_eq!(
            summary(&[3.0, 1.0, 5.0, 4.0]),
            "First 3, last 4, min 1, max 5"
        );
        assert_eq!(summary(&[]), "");
    }
}
