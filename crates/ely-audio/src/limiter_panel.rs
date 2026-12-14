//! 1353 LimiterPanel: a limiter: the output ceiling on a fader and as a big figure, the input and output peaks, and true-peak detection. (compose 39f40aa2)

use ely_nsh_base::{PeakMeterVariant, SegmentDisplayVariant, Size, StackVariant, fader, peak_meter, segment_display, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LimiterPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LimiterPanelProps {
    /// The ceiling in dBFS, -12 to 0.
    #[prop(default)]
    pub ceiling: Prop<f32>,
    /// The input and output peaks in dBFS.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// True-peak detection is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// LED or LCD figure.
    #[prop(default)]
    pub variant: Prop<LimiterPanelVariant>,
}

/// The looks of [`LimiterPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LimiterPanelVariant {
    /// An LED figure.
    #[default]
    Led,
    /// An LCD figure.
    Lcd,
}

/// What a [`LimiterPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LimiterPanelEvent {
    /// The ceiling moved.
    #[args(dbfs)]
    Ceiling(f32),
    /// True peak was switched.
    #[args(on)]
    TruePeak(bool),
}

/// a limiter: the output ceiling on a fader and as a big figure, the input and output peaks, and true-peak detection.
#[component]
pub fn LimiterPanel(props: LimiterPanelProps, cx: Scope<LimiterPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let top = signal(props.ceiling.get_untracked());
            effect(move || top.set(props.ceiling.get()));
            stack().variant(StackVariant::Row)
                .child(
                    fader().label(copy::LI_CEILING()).value(Prop::bind(move || top.get())).min(-12.0).max(0.0).step(0.1).size(Size::Small).on_change(move |v: &f32| { top.set(*v); cx.emit(LimiterPanelEvent::Ceiling(*v)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segment_display().label(copy::LI_FIGURE()).value(Prop::bind(move || SharedString::from(format!("{:.1}", top.get())))).unit(copy::LI_UNIT()).places(5).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { LimiterPanelVariant::Led => SegmentDisplayVariant::Led, LimiterPanelVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            peak_meter().label(copy::LI_PEAKS()).channels(split(copy::LI_SIDES())).values(props.levels).labels(split(copy::LI_PEAK_WORDS())).variant(PeakMeterVariant::Zones).size(Size::Small)
                        )
                        .child(
                            switch().label(copy::LI_TRUE_PEAK()).hint(copy::LI_TRUE_PEAK_HINT()).on(copy::LI_ON()).off(copy::LI_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(LimiterPanelEvent::TruePeak(*v)))
                        )
                )
        })
    })
}
