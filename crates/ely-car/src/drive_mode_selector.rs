//! 1683 DriveModeSelector: the drive modes as cards, each with what it does, and a radar of how the chosen one sets the car. (compose eaaaed5c)

use ely_nsh_base::{RadarChartVariant, RadioGroupVariant, StackVariant, radar_chart, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

const TRAITS: [[f64; 4]; 4] = [[2.0, 2.0, 5.0, 5.0], [3.0, 3.0, 4.0, 3.0], [5.0, 5.0, 2.0, 1.0], [1.0, 2.0, 4.0, 3.0]];

/// The props of [`DriveModeSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriveModeSelectorProps {
    /// The mode chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// A filled or outline radar.
    #[prop(default)]
    pub variant: Prop<DriveModeSelectorVariant>,
}

/// The looks of [`DriveModeSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriveModeSelectorVariant {
    /// A filled radar.
    #[default]
    Filled,
    /// An outline radar.
    Outline,
}

/// What a [`DriveModeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriveModeSelectorEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Change(u32),
}

/// the drive modes as cards, each with what it does, and a radar of how the chosen one sets the car.
#[component]
pub fn DriveModeSelector(props: DriveModeSelectorProps, cx: Scope<DriveModeSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(props.value.get_untracked());
            effect(move || mode.set(props.value.get()));
            stack().variant(StackVariant::Row)
                .child(
                    radio_group().label(copy::DS_LABEL()).items(split(copy::DS_MODES())).hints(split(copy::DS_HINTS())).value(Prop::bind(move || mode.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| { mode.set(*i); cx.emit(DriveModeSelectorEvent::Change(*i)) })
                )
                .child(
                    radar_chart().label(copy::DS_PROFILE()).axes(split(copy::DS_AXES())).series(Prop::bind(move || vec![SharedString::from(ely_nsh_base::copy::parts(copy::DS_MODES()).into_iter().nth(mode.get() as usize).unwrap_or_default())])).values(Prop::bind(move || vec![TRAITS[(mode.get() as usize).min(3)].to_vec()]))
                        .variant(Prop::bind(move || match props.variant.get() { DriveModeSelectorVariant::Filled => RadarChartVariant::Filled, DriveModeSelectorVariant::Outline => RadarChartVariant::Outline }))
                )
        })
    })
}
