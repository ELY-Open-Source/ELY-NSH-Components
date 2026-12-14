//! 2472 IntersectionView: a live junction: the camera feed, the queue on each approach on a radar, and which approach has green. (compose 13cd6e1b)

use ely_nsh_base::{DescriptionListVariant, RadarChartVariant, StackVariant, VideoFrameVariant, description_list, radar_chart, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntersectionView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntersectionViewProps {
    /// The junction.
    #[prop(default)]
    pub junction: Prop<SharedString>,
    /// The camera stream.
    #[prop(default)]
    pub camera: Prop<SharedString>,
    /// The approaches, clockwise from north.
    #[prop(default)]
    pub approaches: Prop<Vec<SharedString>>,
    /// Vehicles queued on each approach.
    #[prop(default)]
    pub queues: Prop<Vec<f64>>,
    /// The approach with green.
    #[prop(default)]
    pub green: Prop<u32>,
    /// A monitor or a bare frame.
    #[prop(default)]
    pub variant: Prop<IntersectionViewVariant>,
}

/// The looks of [`IntersectionView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntersectionViewVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// A bare frame.
    Bare,
}

/// What a [`IntersectionView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntersectionViewEvent {
    /// The feed was paused or resumed.
    #[args(paused)]
    Pause(bool),
}

/// a live junction: the camera feed, the queue on each approach on a radar, and which approach has green.
#[component]
pub fn IntersectionView(props: IntersectionViewProps, cx: Scope<IntersectionViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.camera).title(props.junction).timecode(copy::IV_TIMECODE()).live(copy::IV_LIVE()).paused(copy::IV_PAUSED()).play(copy::IV_PLAY()).pause(copy::IV_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { IntersectionViewVariant::Monitor => VideoFrameVariant::Monitor, IntersectionViewVariant::Bare => VideoFrameVariant::Bare }))
                        .on_pause(move |b: &bool| cx.emit(IntersectionViewEvent::Pause(*b)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            radar_chart().label(copy::IV_QUEUES()).axes(props.approaches).series(split(copy::IV_SERIES())).values(Prop::bind(move || vec![props.queues.get()])).variant(RadarChartVariant::Filled)
                        )
                        .child(
                            description_list().title(copy::IV_SIGNAL()).terms(split(copy::IV_TERMS())).details(Prop::bind(move || vec![props.approaches.with(|a| a.get(props.green.get() as usize).cloned().unwrap_or_default())])).variant(DescriptionListVariant::Cells)
                        )
                )
        })
    })
}
