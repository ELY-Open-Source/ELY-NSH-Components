//! 2314 DemandResponseEvent: a demand response event: its window, the load shed so far against the target, the shed at each site, and a switch to take part. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, CardVariant, ProgressBarVariant, bar_chart, card, progress_bar, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DemandResponseEvent`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DemandResponseEventProps {
    /// The event.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// When it runs.
    #[prop(default)]
    pub window: Prop<SharedString>,
    /// The load to shed.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The sites taking part.
    #[prop(default)]
    pub sites: Prop<Vec<SharedString>>,
    /// The load each site has shed.
    #[prop(default)]
    pub shed: Prop<Vec<f64>>,
    /// Taking part.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// An outline or ink.
    #[prop(default)]
    pub variant: Prop<DemandResponseEventVariant>,
}

/// The looks of [`DemandResponseEvent`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DemandResponseEventVariant {
    /// An outline.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`DemandResponseEvent`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DemandResponseEventEvent {
    /// Taking part was switched.
    #[args(join)]
    Join(bool),
}

/// a demand response event: its window, the load shed so far against the target, the shed at each site, and a switch to take part.
#[component]
pub fn DemandResponseEvent(props: DemandResponseEventProps, cx: Scope<DemandResponseEventEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || { let t = props.target.get(); if t <= 0.0 { 0.0 } else { (props.shed.with(|s| s.iter().sum::<f64>()) / t * 100.0).clamp(0.0, 100.0) } };
            card().title(props.title).body(props.window).meta(copy::DR_META())
                .variant(Prop::bind(move || match props.variant.get() { DemandResponseEventVariant::Outline => CardVariant::Outline, DemandResponseEventVariant::Ink => CardVariant::Ink }))
                .child(
                    progress_bar().label(copy::DR_PROGRESS()).value(Prop::bind(share)).format(copy::DR_PERCENT()).variant(ProgressBarVariant::Fill)
                )
                .child(
                    bar_chart().label(copy::DR_SITES()).series(split(copy::DR_SERIES())).values(Prop::bind(move || vec![props.shed.get()])).categories(props.sites).unit(copy::DR_KW()).variant(BarChartVariant::Grouped)
                )
                .child(
                    switch().label(copy::DR_JOIN()).on(copy::DR_IN()).off(copy::DR_OUT()).checked(props.checked).on_change(move |b: &bool| cx.emit(DemandResponseEventEvent::Join(*b)))
                )
        })
    })
}
