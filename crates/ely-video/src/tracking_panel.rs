//! 1415 TrackingPanel: the tracker: keys to track back or on, by a frame or to the end, how far it has tracked, and a lamp while it runs. (compose dd463052)

use ely_nsh_base::{ButtonGroupVariant, LedIndicatorVariant, ProgressBarVariant, Size, StackVariant, button_group, led_indicator, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrackingPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrackingPanelProps {
    /// How far the track has run, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// It tracks now.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Fill or cells bar.
    #[prop(default)]
    pub variant: Prop<TrackingPanelVariant>,
}

/// The looks of [`TrackingPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrackingPanelVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A bar of cells.
    Cells,
}

/// What a [`TrackingPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrackingPanelEvent {
    /// A key was pressed: 0 back to the start, 1 one frame back, 2 one frame on, 3 on to the end.
    #[args(action)]
    Track(u32),
}

/// the tracker: keys to track back or on, by a frame or to the end, how far it has tracked, and a lamp while it runs.
#[component]
pub fn TrackingPanel(props: TrackingPanelProps, cx: Scope<TrackingPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    button_group().label(copy::TK_KEYS_LABEL()).items(split(copy::TK_KEYS())).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(TrackingPanelEvent::Track(*k)))
                )
                .child(
                    progress_bar().label(copy::TK_PROGRESS()).value(props.progress).format(copy::TK_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { TrackingPanelVariant::Fill => ProgressBarVariant::Fill, TrackingPanelVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    led_indicator().label(copy::TK_LAMP()).lit(props.running).on(copy::TK_TRACKING()).off(copy::TK_IDLE()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
        })
    })
}
