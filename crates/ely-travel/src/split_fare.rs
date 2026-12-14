//! 1745 SplitFare: splitting the fare: the riders to split with, each one's share on a pie, and a key to send the requests. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, PieChartVariant, StackVariant, TagInputVariant, button, pie_chart, stack, tag_input};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SplitFare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SplitFareProps {
    /// The riders, the user first.
    #[prop(default)]
    pub riders: Prop<Vec<SharedString>>,
    /// The fare.
    #[prop(default)]
    pub fare: Prop<f64>,
    /// A pie or a donut.
    #[prop(default)]
    pub variant: Prop<SplitFareVariant>,
}

/// The looks of [`SplitFare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SplitFareVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// What a [`SplitFare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SplitFareEvent {
    /// Send was pressed with the riders.
    #[args(riders)]
    Send(Vec<String>),
}

/// splitting the fare: the riders to split with, each one's share on a pie, and a key to send the requests.
#[component]
pub fn SplitFare(props: SplitFareProps, cx: Scope<SplitFareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let people = signal(props.riders.get_untracked().iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || people.set(props.riders.get().iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            stack().variant(StackVariant::Row)
                .child(
                    tag_input().label(copy::SF_RIDERS()).tags(Prop::bind(move || people.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).add(copy::SF_ADD()).placeholder(copy::SF_PLACEHOLDER()).remove(copy::SF_REMOVE()).variant(TagInputVariant::Outline)
                        .on_add(move |t: &String| people.update(|p| p.push(t.clone()))).on_remove(move |i: &u32| people.update(|p| { if (*i as usize) < p.len() { p.remove(*i as usize); } }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            pie_chart().label(copy::SF_SHARES()).slices(Prop::bind(move || people.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).values(Prop::bind(move || { let n = people.with(|p| p.len()).max(1); vec![props.fare.get() / n as f64; n] })).unit(copy::SF_CURRENCY()).total(copy::SF_TOTAL())
                                .variant(Prop::bind(move || match props.variant.get() { SplitFareVariant::Pie => PieChartVariant::Pie, SplitFareVariant::Donut => PieChartVariant::Donut }))
                        )
                        .child(
                            button().label(copy::SF_SEND()).variant(ButtonVariant::Accent).on_press(move || cx.emit(SplitFareEvent::Send(people.get_untracked())))
                        )
                )
        })
    })
}
