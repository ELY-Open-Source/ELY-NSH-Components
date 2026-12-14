//! 2058 HeadlineAbTest: two or more headlines run against each other: each with its share of readers, clicks and click rate, the leader marked, the confidence, and a key to keep a winner. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, NumberDisplayVariant, ProgressBarVariant, Size, StackVariant, TagVariant, TextVariant, button, number_display, progress_bar, stack, tag, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeadlineAbTest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeadlineAbTestProps {
    /// The headlines tried.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// How many saw each.
    #[prop(default)]
    pub views: Prop<Vec<u32>>,
    /// How many clicked each.
    #[prop(default)]
    pub clicks: Prop<Vec<u32>>,
    /// The confidence in the leader, 0 to 100.
    #[prop(default)]
    pub confidence: Prop<f64>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<HeadlineAbTestVariant>,
}

/// The looks of [`HeadlineAbTest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeadlineAbTestVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`HeadlineAbTest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HeadlineAbTestEvent {
    /// A headline was kept.
    #[args(headline)]
    Keep(u32),
}

/// two or more headlines run against each other: each with its share of readers, clicks and click rate, the leader marked, the confidence, and a key to keep a winner.
#[component]
pub fn HeadlineAbTest(props: HeadlineAbTestProps, cx: Scope<HeadlineAbTestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rate = move |i: usize| { let v = props.views.with(|v| v.get(i).copied().unwrap_or(0)); if v == 0 { 0.0 } else { props.clicks.with(|c| c.get(i).copied().unwrap_or(0)) as f64 / v as f64 * 100.0 } };
            let lead = move || (0..props.headlines.with(|h| h.len())).max_by(|a, b| rate(*a).total_cmp(&rate(*b))).unwrap_or(0);
            let rows = dynamic(move || { let best = lead(); let look = match props.variant.get() { HeadlineAbTestVariant::Fill => ProgressBarVariant::Fill, HeadlineAbTestVariant::Cells => ProgressBarVariant::Cells };
              stack().variant(StackVariant::Column).children(props.headlines.get().into_iter().enumerate().map(move |(i, h)|
                stack().variant(StackVariant::Column)
                  .child(stack().variant(StackVariant::Row).child(text().text(h).variant(TextVariant::Body)).child(if i == best { tag().label(copy::HT_LEADER()).variant(TagVariant::Ink).size(Size::Small).into_element() } else { stack().variant(StackVariant::Row).into_element() }))
                  .child(progress_bar().label(SharedString::from(copy::HT_STATS().replace("{views}", &props.views.with(|v| v.get(i).copied().unwrap_or(0)).to_string()).replace("{clicks}", &props.clicks.with(|c| c.get(i).copied().unwrap_or(0)).to_string()))).value(rate(i).min(100.0)).format(copy::HT_RATE()).variant(look).size(Size::Small))
                  .child(button().label(copy::HT_KEEP()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(HeadlineAbTestEvent::Keep(i as u32)))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::HT_CONFIDENCE()).value(props.confidence).decimals(0u32).unit("%").variant(NumberDisplayVariant::Plain)
                )
                .child(
                    rows
                )
        })
    })
}
