//! ChartLegend: one latching key per series, its ink as an 8pt square (hollow while hidden) beside its name; one keyboard stop whose arrow keys move between the keys.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    chart::ink,
    tokens::{LINE, RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The props of [`ChartLegend`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChartLegendProps {
    /// What screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The series' names, in the chart's order, so each takes the chart's ink.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// The indices of the series the chart hides.
    #[prop(default)]
    pub hidden: Prop<Vec<u32>>,
    /// Small, default or large keys.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`ChartLegend`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChartLegendEvent {
    /// A key was pressed: the series' index and whether it should now show.
    #[args(index, shown)]
    Toggle(u32, bool),
}

/// What a key says it does: hide a shown series, show a hidden one.
pub fn action(name: &str, shown: bool) -> String {
    let template = if shown {
        copy::LEGEND_HIDE
    } else {
        copy::LEGEND_SHOW
    };
    template.replace("{series}", name)
}

/// The keys in NSH's toolbar; each latches on NSH's toggle and eases its swatch in 120 ms.
#[component]
pub fn ChartLegend(props: ChartLegendProps, cx: Scope<ChartLegendEvent>) -> impl IntoElement {
    let height = move || match props.size.get() {
        Size::Small => px(24.0),
        Size::Default => px(32.0),
        Size::Large => px(40.0),
    };
    let key = move |i: usize| {
        let shown = move || props.hidden.with(|h| !h.contains(&(i as u32)));
        let name = move || props.series.with(|s| s.get(i).cloned().unwrap_or_default());
        let swatch = view()
            .w(px(8.0))
            .h(px(8.0))
            .border(LINE)
            .border_color(move || ink(i))
            .bg(move || {
                if shown() {
                    ink(i)
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_all()
            .duration(QUICK_MS);
        let face = nsh_base::toggle()
            .pressed(shown)
            .accessibility_label(move || Some(SharedString::from(action(&name(), shown()))))
            .on_change(move |on: &bool| cx.emit(ChartLegendEvent::Toggle(i as u32, *on)))
            .flex_row()
            .items_center()
            .gap(SPACE_SMALL)
            .h(height)
            .px(px(8.0))
            .rounded(RADIUS)
            .transition_all()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(swatch)
            .child(label(name).text_color(move || theme().foreground));
        touch_target(face)
    };
    let count = computed(move || props.series.with(|s| s.len()));
    nsh_base::toolbar()
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(SPACE_SMALL)
        .child(dynamic(move || {
            (0..count.get()).map(key).collect::<Vec<_>>()
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_names_what_pressing_it_does() {
        assert_eq!(action("Drums", true), "Hide Drums");
        assert_eq!(action("Bass", false), "Show Bass");
    }
}
