//! 2481 SpeedCamera: a speed camera: the last speed on a dial against the limit, speeds by hour as boxes, and the latest captures. (compose 5fb7f096)

use ely_nsh_base::{AnalogGaugeVariant, BoxPlotVariant, PanelVariant, Size, StackVariant, analog_gauge, box_plot, list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpeedCamera`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpeedCameraProps {
    /// The camera.
    #[prop(default)]
    pub camera: Prop<SharedString>,
    /// The limit, in km/h.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The last speed, in km/h.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Speeds measured in each hour.
    #[prop(default)]
    pub speeds: Prop<Vec<Vec<f64>>>,
    /// The latest captures, newest first.
    #[prop(default)]
    pub captures: Prop<Vec<SharedString>>,
    /// A panel or ink dial.
    #[prop(default)]
    pub variant: Prop<SpeedCameraVariant>,
}

/// The looks of [`SpeedCamera`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpeedCameraVariant {
    /// A panel dial.
    #[default]
    Panel,
    /// An ink dial.
    Ink,
}

/// a speed camera: the last speed on a dial against the limit, speeds by hour as boxes, and the latest captures.
#[component]
pub fn SpeedCamera(props: SpeedCameraProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.camera).meta(Prop::bind(move || SharedString::from(copy::SC_LIMIT().replace("{n}", &format!("{:.0}", props.limit.get()))))).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            analog_gauge().label(copy::SC_DIAL()).value(Prop::bind(move || props.speed.get() as f32)).min(0.0).max(Prop::bind(move || (props.limit.get() * 2.0) as f32)).labels(split(copy::SC_DIAL_WORDS())).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { SpeedCameraVariant::Panel => AnalogGaugeVariant::Panel, SpeedCameraVariant::Ink => AnalogGaugeVariant::Ink }))
                        )
                        .child(
                            list().label(copy::SC_CAPTURES()).items(props.captures).empty(copy::SC_NONE()).size(Size::Small)
                        )
                )
                .child(
                    box_plot().label(copy::SC_HOURS()).groups(props.hours).values(props.speeds).unit(copy::SC_UNIT()).variant(BoxPlotVariant::Box)
                )
        })
    })
}
