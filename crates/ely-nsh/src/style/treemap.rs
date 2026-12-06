//! Treemap: each item a squarified tile in proportion to its value, every tile in the accent with 2pt of ground between tiles, its name in the tile where it fits.

use nsh_base::{
    plot::{PlotAccessibilityValue, RowClass, TreemapSort, plot},
    theme,
};
use nsh_core::{
    element::{RowAccessor, RowText, Rows},
    prelude::*,
};

use super::{
    chart::{empty, frame, hover_to, notice, plot_height, plot_motion, stage},
    pie_chart::ChartSlice,
    tokens::{FONT_MONO, Size, TEXT_LABEL, WEIGHT_VALUE},
};
use crate::{
    copy,
    headless::chart::{Layout, number, share_of, shares},
};

/// The props of [`Treemap`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreemapProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The items, each a name and a value of 0 or more.
    #[prop(default)]
    pub items: Prop<Vec<ChartSlice>>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`Treemap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreemapEvent {
    /// The pointer or the keys came to another item: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// Why `items` cannot be drawn: a value a chart cannot draw, or one below zero.
pub fn invalid(items: &[ChartSlice]) -> Option<String> {
    if let Some(why) = crate::headless::chart::invalid(items.iter().map(|s| &s.value)) {
        return Some(why);
    }
    items
        .iter()
        .find(|s| s.value < 0.0)
        .map(|s| copy::PIE_NEGATIVE.replace("{name}", &s.name))
}

/// What screen readers and the readout give for item `i`: its name, value and share of the whole.
pub fn item_text(items: &[ChartSlice], i: usize) -> String {
    let values: Vec<f64> = items.iter().map(|s| s.value).collect();
    items.get(i).map_or_else(String::new, |s| {
        copy::TREEMAP_NODE
            .replace("{name}", &s.name)
            .replace("{value}", &number(s.value))
            .replace("{percent}", &share_of(&values, i))
    })
}

/// NSH's treemap: tiles in the accent, names in its foreground in mono, largest first; the keys and the pointer step through the items.
#[component]
pub fn Treemap(props: TreemapProps, cx: Scope<TreemapEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let problem = computed(move || {
        let out = props.items.with(|s| invalid(s));
        if let Some(e) = &out {
            log::error!("Treemap: {e}");
        }
        out
    });
    // Each item's text, worked out once per data change, so a moving finger only clones a shared string.
    let texts = computed(move || -> Vec<SharedString> {
        props
            .items
            .with(|s| (0..s.len()).map(|i| item_text(s, i).into()).collect())
    });
    let readout = move || -> SharedString {
        match (hovered.get(), problem.with(Option::is_none)) {
            (Some(i), true) => texts.with(|t| t.get(i as usize).cloned().unwrap_or_default()),
            _ => SharedString::default(),
        }
    };
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(TreemapEvent::Hover(index));
    };
    // The plot is built once per state (a problem, nothing drawn, tiles); values and names change in place.
    let shape = computed(move || match problem.get() {
        Some(e) => Err(e),
        None => Ok(props.items.with(|s| s.iter().any(|s| s.value > 0.0))),
    });
    let chart = move || -> AnyElement {
        match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(false) => return empty().into_element(),
            Ok(true) => {}
        }
        let tiles = nsh_base::plot::treemap()
            .value(RowAccessor::key("v"))
            .sort(TreemapSort::Value)
            .padding_inner(px(2.0))
            .leaf_class(RowClass::from_fn(|_| SharedString::from("fill-primary")))
            // Read with tracking, so a rename gives the labels a new accessor without rebuilding the plot.
            .label(move || {
                let names: Vec<SharedString> = props
                    .items
                    .with(|s| s.iter().map(|s| s.name.clone()).collect());
                Some(RowText::from_fn(move |i| {
                    names.get(i).cloned().unwrap_or_default()
                }))
            })
            .label_style(move |s| {
                s.p(px(8.0))
                    .font_family(FONT_MONO.family)
                    .text_size(TEXT_LABEL)
                    .font_weight(WEIGHT_VALUE)
                    .text_color(move || theme().primary_foreground)
            });
        let plot = plot()
            .data(move || {
                props.items.with(|s| {
                    let v: Vec<f64> = s.iter().map(|s| s.value).collect();
                    Rows::from_columns(s.len(), [("v".into(), shares(&v))])
                })
            })
            .w_full()
            .h(move || plot_height(props.size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .on_hover_change(hover_to(pick_one))
            .child(tiles);
        stage(
            plot,
            hovered,
            || (0.0, 0.0),
            move || Layout::Tiles(props.items.with(|s| s.iter().map(|s| s.value).collect())),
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

    fn s(name: &'static str, value: f64) -> ChartSlice {
        ChartSlice {
            name: name.into(),
            value,
        }
    }

    #[test]
    fn tiles_need_finite_values_of_zero_or_more() {
        assert_eq!(invalid(&[s("a", 1.0), s("b", 0.0)]), None);
        assert_eq!(invalid(&[s("a", -1.0)]).unwrap(), "Negative value in a");
        assert_eq!(
            invalid(&[s("a", f64::NAN)]).unwrap(),
            "Values that are not numbers: 1"
        );
        assert!(item_text(&[s("Drums", 3.0), s("Bass", 1.0)], 0).starts_with("Drums: 3, 75"));
    }
}
