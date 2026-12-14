//! 1214 ProfilerTimeline: frame by frame through a recording: each frame's time as a bar, a rail to step to a frame, that frame's script, layout and paint time, and how many frames ran over budget. (compose 849b3d11)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, ScrubberVariant, StackVariant, TextVariant, bar_chart, description_list, scrubber, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProfilerTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProfilerTimelineProps {
    /// Each frame's time in milliseconds.
    #[prop(default)]
    pub frames: Prop<Vec<f64>>,
    /// Each frame's script, layout and paint time.
    #[prop(default)]
    pub breakdown: Prop<Vec<Vec<f64>>>,
    /// The frame budget in milliseconds.
    #[prop(default)]
    pub budget: Prop<f64>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<ProfilerTimelineVariant>,
}

/// The looks of [`ProfilerTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProfilerTimelineVariant {
    /// Grouped.
    #[default]
    Grouped,
    /// Stacked.
    Stacked,
}

/// What a [`ProfilerTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProfilerTimelineEvent {
    /// Another frame was chosen.
    #[args(frame)]
    Frame(u32),
}

/// frame by frame through a recording: each frame's time as a bar, a rail to step to a frame, that frame's script, layout and paint time, and how many frames ran over budget.
#[component]
pub fn ProfilerTimeline(props: ProfilerTimelineProps, cx: Scope<ProfilerTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = move || props.frames.with(|f| f.len().saturating_sub(1)) as f64;
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::PF_LABEL()).series(vec![SharedString::from(copy::PF_FRAME())]).unit(copy::PF_UNIT()).values(Prop::bind(move || vec![props.frames.get()]))
                        .categories(Prop::bind(move || props.frames.with(|f| (1..=f.len()).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ProfilerTimelineVariant::Grouped => BarChartVariant::Grouped, ProfilerTimelineVariant::Stacked => BarChartVariant::Stacked }))
                )
                .child(
                    scrubber().label(copy::PF_SCRUB()).value(Prop::bind(move || at.get() as f64)).duration(Prop::bind(last)).buffered(Prop::bind(last)).marks(Vec::<f64>::new()).chapters(Vec::<SharedString>::new()).buffer_label(copy::PF_LOADED())
                        .variant(ScrubberVariant::Rail).on_seek(move |s: &f64| { let f = s.round().max(0.0) as u32; at.set(f); cx.emit(ProfilerTimelineEvent::Frame(f)) })
                )
                .child(
                    description_list().terms(split(copy::PF_PARTS())).variant(DescriptionListVariant::Cells)
                        .title(Prop::bind(move || SharedString::from(copy::PF_FRAME_N().replace("{n}", &(at.get() + 1).to_string()))))
                        .details(Prop::bind(move || props.breakdown.with(|b| b.get(at.get() as usize).map(|r| r.iter().map(|x| SharedString::from(copy::PF_MS().replace("{n}", &format!("{x:.2}")))).collect::<Vec<_>>()).unwrap_or_default())))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::PF_OVER().replace("{n}", &props.frames.with(|f| f.iter().filter(|x| **x > props.budget.get()).count()).to_string()))))
                )
        })
    })
}
