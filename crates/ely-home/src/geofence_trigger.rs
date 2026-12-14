//! 1583 GeofenceTrigger: run when people arrive or leave: arrive or leave, how far from home counts, and whose phones. (compose 7fde77d6)

use ely_nsh_base::{ChipSelectVariant, NumberRange, Size, SliderVariant, StackVariant, chip_select, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GeofenceTrigger`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GeofenceTriggerProps {
    /// The distance from home that counts, in metres.
    #[prop(default)]
    pub radius: Prop<f64>,
    /// The people with the app.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// The people whose phones count.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// A bar or stepped rail.
    #[prop(default)]
    pub variant: Prop<GeofenceTriggerVariant>,
}

/// The looks of [`GeofenceTrigger`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GeofenceTriggerVariant {
    /// A bar.
    #[default]
    Bar,
    /// A stepped rail.
    Steps,
}

/// What a [`GeofenceTrigger`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GeofenceTriggerEvent {
    /// The moment changed: 0 arrive, 1 leave.
    #[args(moment)]
    When(u32),
    /// The distance moved.
    #[args(metres)]
    Radius(f64),
    /// The people chosen changed.
    #[args(names)]
    People(Vec<String>),
}

/// run when people arrive or leave: arrive or leave, how far from home counts, and whose phones.
#[component]
pub fn GeofenceTrigger(props: GeofenceTriggerProps, cx: Scope<GeofenceTriggerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::GF_WHEN()).items(split(copy::GF_MOMENTS())).value(0).size(Size::Small).on_change(move |i: &u32| cx.emit(GeofenceTriggerEvent::When(*i)))
                )
                .child(
                    slider().label(copy::GF_RADIUS()).format(copy::GF_METRES()).value(Prop::bind(move || vec![props.radius.get()])).range(NumberRange::new(100.0, 2000.0, 100.0))
                        .variant(Prop::bind(move || match props.variant.get() { GeofenceTriggerVariant::Bar => SliderVariant::Bar, GeofenceTriggerVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| cx.emit(GeofenceTriggerEvent::Radius(v.first().copied().unwrap_or(100.0))))
                )
                .child(
                    chip_select().label(copy::GF_WHO()).items(props.people).value(props.chosen).size(Size::Small).variant(ChipSelectVariant::Accent)
                        .on_change(move |v: &Vec<String>| cx.emit(GeofenceTriggerEvent::People(v.clone())))
                )
        })
    })
}
