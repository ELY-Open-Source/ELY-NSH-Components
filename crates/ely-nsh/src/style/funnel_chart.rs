//! FunnelChart: one row per step, its name, a centered accent bar scaled to its share of the first step on the UI thread, and its value with that share in mono.

use nsh_base::theme;
use nsh_core::{TransformKind, prelude::*};

use super::{
    chart::{empty, notice},
    pie_chart::ChartSlice,
    tokens::{FONT_MONO, SPACE, SPACE_SMALL, Size, TEXT_LABEL, WEIGHT_VALUE},
    typography::label,
};
use crate::{
    copy,
    headless::{
        chart::{number, percent},
        motion::{ENTER_MS, animate, ease_out},
    },
};

/// The props of [`FunnelChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FunnelChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The steps in order, the first the widest.
    #[prop(default)]
    pub steps: Prop<Vec<ChartSlice>>,
    /// Small, default or large bars.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// Why `steps` cannot be drawn: a value a chart cannot draw, one below zero, or a first step of zero.
pub fn invalid(steps: &[ChartSlice]) -> Option<String> {
    if let Some(why) = crate::headless::chart::invalid(steps.iter().map(|s| &s.value)) {
        return Some(why);
    }
    if let Some(s) = steps.iter().find(|s| s.value < 0.0) {
        return Some(copy::PIE_NEGATIVE.replace("{name}", &s.name));
    }
    steps
        .first()
        .filter(|s| s.value == 0.0)
        .map(|_| copy::FUNNEL_FIRST_ZERO.to_string())
}

/// How much of the bar's width step `i` fills: its value against the largest step, so no bar runs past its track.
fn share(steps: &[ChartSlice], i: usize) -> f32 {
    let top = steps.iter().map(|s| s.value).fold(0.0, f64::max);
    match steps.get(i) {
        Some(s) if top > 0.0 => (s.value / top) as f32,
        _ => 0.0,
    }
}

/// What screen readers hear for step `i`.
pub fn step_text(steps: &[ChartSlice], i: usize) -> String {
    let first = steps.first().map_or(0.0, |s| s.value);
    steps.get(i).map_or_else(String::new, |s| {
        copy::FUNNEL_STEP
            .replace("{name}", &s.name)
            .replace("{value}", &number(s.value))
            .replace("{percent}", &percent(s.value, first))
    })
}

fn bar_height(size: Size) -> Points {
    match size {
        Size::Small => px(16.0),
        Size::Default => px(24.0),
        Size::Large => px(32.0),
    }
}

fn mono(t: impl IntoReactive<SharedString>) -> Text {
    text(t)
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .text_size(TEXT_LABEL)
        .font_weight(WEIGHT_VALUE)
        .text_color(move || theme().foreground)
}

/// A list of steps; each row reads its name, value and share of the first, and its bar eases to new values in 200 ms.
#[component]
pub fn FunnelChart(props: FunnelChartProps) -> impl IntoElement {
    let problem = computed(move || {
        let out = props.steps.with(|s| invalid(s));
        if let Some(e) = &out {
            log::error!("FunnelChart: {e}");
        }
        out
    });
    let shape = computed(move || match problem.get() {
        Some(e) => Err(e),
        None => Ok(props.steps.with(|s| s.len())),
    });
    let row = move |i: usize| {
        let shown = animated_value(props.steps.with_untracked(|s| share(s, i)));
        effect(move || {
            animate(
                shown,
                props.steps.with(|s| share(s, i)),
                ENTER_MS,
                ease_out(),
            );
        });
        let at = move || props.steps.with(|s| s.get(i).cloned().unwrap_or_default());
        view()
            .flex_row()
            .items_center()
            .gap(SPACE)
            .w_full()
            .role(AccessibilityRole::Text)
            .label(move || props.steps.with(|s| SharedString::from(step_text(s, i))))
            .child(mono(move || at().name).w(px(96.0)).number_of_lines(1u32))
            .child(
                view()
                    .flex_1()
                    .h(move || bar_height(props.size.get()))
                    .child(
                        view()
                            .w_full()
                            .h_full()
                            .bg(move || theme().primary)
                            .origin_left()
                            .bind_transform(TransformKind::ScaleX, &shown),
                    ),
            )
            .child(
                mono(move || {
                    props.steps.with(|s| {
                        let first = s.first().map_or(0.0, |f| f.value);
                        SharedString::from(format!(
                            "{} {}",
                            number(at().value),
                            percent(at().value, first)
                        ))
                    })
                })
                .w(px(96.0))
                .text_right(),
            )
    };
    let body = move || -> AnyElement {
        match shape.get() {
            Err(e) => notice(SharedString::from(e)).into_element(),
            Ok(0) => empty().into_element(),
            Ok(n) => view()
                .flex_col()
                .gap(SPACE_SMALL)
                .w_full()
                // A group: iOS keeps each step's reading reachable inside a named container.
                .role(AccessibilityRole::Group)
                .label(move || props.label.get())
                .children((0..n).map(row).collect::<Vec<_>>())
                .into_element(),
        }
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(label(props.label).accessibility_elements_hidden(true))
        .child(dynamic(body))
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
    fn steps_read_their_share_of_the_first() {
        let steps = [s("Recorded", 200.0), s("Mixed", 50.0)];
        assert_eq!(share(&steps, 1), 0.25);
        assert!(step_text(&steps, 1).starts_with("Mixed: 50, 25"));
        assert_eq!(invalid(&steps), None);
        assert!(invalid(&[s("a", 0.0), s("b", 1.0)]).is_some());
        assert!(invalid(&[s("a", 3.0), s("b", -1.0)]).is_some());
    }
}
