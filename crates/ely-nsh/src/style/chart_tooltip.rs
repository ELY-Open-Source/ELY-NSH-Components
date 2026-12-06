//! ChartTooltip: the readout a chart's pointer leads, a title and one row per series with its ink, name and value in mono, inside a 1pt frame on the ground.

use nsh_base::theme;
use nsh_core::{AccessibilityValue, prelude::*};

use super::{
    chart::ink,
    pie_chart::ChartSlice,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, TEXT_LABEL, WEIGHT_VALUE},
    typography::label,
};
use crate::{copy, headless::chart::number};

/// The props of [`ChartTooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartTooltipProps {
    /// The row it reads, uppercased on top: a category or a date.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Each series' name and value at that row, in the chart's order, so each takes the chart's ink.
    #[prop(default)]
    pub items: Prop<Vec<ChartSlice>>,
    /// Small, default or large type.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What screen readers hear: the title, then each series and its value.
pub fn spoken(title: &str, items: &[ChartSlice]) -> String {
    std::iter::once(title.to_string())
        .chain(items.iter().map(|s| {
            copy::CHART_POINT
                .replace("{series}", &s.name)
                .replace("{value}", &number(s.value))
        }))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The readout; NSH v0.4.0 has no live region, so each new reading is announced.
#[component]
pub fn ChartTooltip(props: ChartTooltipProps) -> impl IntoElement {
    let text_size = move || match props.size.get() {
        Size::Small => px(10.0),
        Size::Default => TEXT_LABEL,
        Size::Large => px(14.0),
    };
    let row = move |i: usize| {
        let at = move || props.items.with(|s| s.get(i).cloned().unwrap_or_default());
        view()
            .flex_row()
            .items_center()
            .gap(SPACE_SMALL)
            .child(view().w(px(8.0)).h(px(8.0)).bg(move || ink(i)))
            .child(
                text(move || at().name)
                    .flex_1()
                    .text_size(text_size)
                    .text_color(move || theme().muted_foreground),
            )
            .child(
                text(move || SharedString::from(number(at().value)))
                    .font_family(FONT_MONO.family)
                    .tabular_nums()
                    .font_weight(WEIGHT_VALUE)
                    .text_size(text_size)
                    .text_color(move || theme().foreground),
            )
    };
    let count = computed(move || props.items.with(|s| s.len()));
    let reading = computed(move || props.items.with(|s| spoken(&props.title.get(), s)));
    effect(move || {
        let r = reading.get();
        if count.get_untracked() > 0 {
            announce_for_accessibility(r);
        }
    });
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .min_w(px(160.0))
        .p(px(12.0))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .role(AccessibilityRole::Region)
        .label(SharedString::from(copy::TOOLTIP_LABEL))
        .accessibility_value(move || {
            Some(AccessibilityValue {
                text: Some(reading.get().as_str().into()),
                ..Default::default()
            })
        })
        .child(label(props.title).accessibility_elements_hidden(true))
        .child(
            view()
                .flex_col()
                .gap(px(4.0))
                .accessibility_elements_hidden(true)
                .child(dynamic(move || {
                    (0..count.get()).map(row).collect::<Vec<_>>()
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reading_names_each_series() {
        let items = [
            ChartSlice {
                name: "Drums".into(),
                value: 4.0,
            },
            ChartSlice {
                name: "Bass".into(),
                value: 2.5,
            },
        ];
        assert_eq!(spoken("Tue", &items), "Tue, Drums: 4, Bass: 2.5");
    }
}
