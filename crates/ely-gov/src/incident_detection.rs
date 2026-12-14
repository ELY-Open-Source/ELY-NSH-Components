//! 2474 IncidentDetection: reviewing what the road cameras detected: one detection at a time with its still and details, confirmed or dismissed, then the next. (compose 13cd6e1b)

use ely_nsh_base::{DescriptionListVariant, ImageVariant, PanelVariant, button_group, description_list, image, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IncidentDetection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IncidentDetectionProps {
    /// Each detection's still.
    #[prop(default)]
    pub stills: Prop<Vec<SharedString>>,
    /// What was detected.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Where.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// When.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How sure the detector is, in percent.
    #[prop(default)]
    pub confidence: Prop<Vec<f64>>,
    /// A framed or plated still.
    #[prop(default)]
    pub variant: Prop<IncidentDetectionVariant>,
}

/// The looks of [`IncidentDetection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IncidentDetectionVariant {
    /// A framed still.
    #[default]
    Frame,
    /// A plated still.
    Plate,
}

/// What a [`IncidentDetection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IncidentDetectionEvent {
    /// A detection was confirmed.
    #[args(detection)]
    Confirm(u32),
    /// A detection was dismissed.
    #[args(detection)]
    Dismiss(u32),
}

/// reviewing what the road cameras detected: one detection at a time with its still and details, confirmed or dismissed, then the next.
#[component]
pub fn IncidentDetection(props: IncidentDetectionProps, cx: Scope<IncidentDetectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let total = move || props.kinds.with(|k| k.len());
            panel().title(Prop::bind(move || SharedString::from(copy::ID_COUNT().replace("{n}", &(at.get() + 1).min(total()).to_string()).replace("{total}", &total().to_string())))).variant(PanelVariant::Inset)
                .child(
                    image().src(Prop::bind(move || props.stills.with(|s| cell(s, at.get())))).alt(copy::ID_STILL()).fallback(copy::ID_NO_STILL()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { IncidentDetectionVariant::Frame => ImageVariant::Frame, IncidentDetectionVariant::Plate => ImageVariant::Plate }))
                )
                .child(
                    description_list().title(Prop::bind(move || props.kinds.with(|k| cell(k, at.get())))).terms(split(copy::ID_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![props.places.with(|p| cell(p, at.get())), props.times.with(|t| cell(t, at.get())), SharedString::from(format!("{:.0}%", props.confidence.with(|c| c.get(at.get()).copied().unwrap_or(0.0))))]))
                )
                .child(
                    button_group().label(copy::ID_ACTIONS()).items(split(copy::ID_KEYS())).disabled(Prop::bind(move || at.get() >= total()))
                        .on_press(move |i: &u32| { let n = at.get() as u32; if *i == 0 { cx.emit(IncidentDetectionEvent::Confirm(n)) } else { cx.emit(IncidentDetectionEvent::Dismiss(n)) }; at.update(|a| *a += 1) })
                )
        })
    })
}
