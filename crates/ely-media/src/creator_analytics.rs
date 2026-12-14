//! 2022 CreatorAnalytics: a channel's numbers: views, watch time, subscribers and revenue as readings with their change and trace, over a span chosen at the top. (compose 91068e5b)

use ely_nsh_base::{SegmentedControlVariant, Size, StackVariant, StatCardVariant, segmented_control, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreatorAnalytics`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreatorAnalyticsProps {
    /// The four readings with their units.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Each reading's change.
    #[prop(default)]
    pub deltas: Prop<Vec<SharedString>>,
    /// Each reading's recent values.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f32>>>,
    /// Plates or ink.
    #[prop(default)]
    pub variant: Prop<CreatorAnalyticsVariant>,
}

/// The looks of [`CreatorAnalytics`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreatorAnalyticsVariant {
    /// Plates.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`CreatorAnalytics`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CreatorAnalyticsEvent {
    /// The span changed.
    #[args(span)]
    Span(u32),
}

/// a channel's numbers: views, watch time, subscribers and revenue as readings with their change and trace, over a span chosen at the top.
#[component]
pub fn CreatorAnalytics(props: CreatorAnalyticsProps, cx: Scope<CreatorAnalyticsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(1u32);
            let cards = dynamic(move || { let look = match props.variant.get() { CreatorAnalyticsVariant::Plate => StatCardVariant::Plate, CreatorAnalyticsVariant::Ink => StatCardVariant::Ink }; let period = split(copy::CR_SPANS()).get(span.get() as usize).cloned().unwrap_or_default();
              stack().variant(StackVariant::Grid).columns(2u16).children(split(copy::CR_METRICS()).into_iter().enumerate().map(move |(i, m)|
                stat_card().label(m).value(props.values.with(|v| v.get(i).cloned().unwrap_or_default())).delta(props.deltas.with(|d| d.get(i).cloned().unwrap_or_default())).up(copy::CR_UP()).down(copy::CR_DOWN()).period(period.clone())
                  .trend(props.trends.with(|t| t.get(i).cloned().unwrap_or_default())).variant(look))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CR_SPAN()).items(split(copy::CR_SPANS())).value(Prop::bind(move || span.get())).variant(SegmentedControlVariant::Solid).size(Size::Small)
                        .on_change(move |i: &u32| { span.set(*i); cx.emit(CreatorAnalyticsEvent::Span(*i)) })
                )
                .child(
                    cards
                )
        })
    })
}
