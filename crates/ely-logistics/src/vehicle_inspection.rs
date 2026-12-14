//! 0794 VehicleInspection: the walk-round check of a vehicle: each part marked pass or defect, the defects counted and called out, notes, submitted with a key. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CalloutVariant, PanelVariant, SegmentedControlVariant, Size, StackVariant, TextAreaVariant, button, callout, panel, segmented_control, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleInspection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleInspectionProps {
    /// The parts checked.
    #[prop(default)]
    pub parts: Prop<Vec<SharedString>>,
    /// Outlined or solid marks.
    #[prop(default)]
    pub variant: Prop<VehicleInspectionVariant>,
}

/// The looks of [`VehicleInspection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleInspectionVariant {
    /// Outlined marks.
    #[default]
    Outline,
    /// Solid marks.
    Solid,
}

/// What a [`VehicleInspection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VehicleInspectionEvent {
    /// The inspection was submitted.
    #[args(defects, note)]
    Submit(Vec<u32>, String),
}

/// the walk-round check of a vehicle: each part marked pass or defect, the defects counted and called out, notes, submitted with a key.
#[component]
pub fn VehicleInspection(props: VehicleInspectionProps, cx: Scope<VehicleInspectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = signal(Vec::<u32>::new());
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let defects = move || marks.with(|m| m.iter().enumerate().filter(|(_, x)| **x == 1).map(|(i, _)| i as u32).collect::<Vec<_>>());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.parts.get().into_iter().enumerate().map(|(i, part)|
                segmented_control().label(part).items(split(copy::VI_MARKS())).value(marks.with(|m| m.get(i).copied().unwrap_or_default())).size(Size::Small)
                    .variant(match props.variant.get() { VehicleInspectionVariant::Outline => SegmentedControlVariant::Outline, VehicleInspectionVariant::Solid => SegmentedControlVariant::Solid })
                    .on_change(move |v: &u32| marks.update(|m| { if m.len() <= i { m.resize(i + 1, 0) } m[i] = *v }))
            )).into_element());
            let found = dynamic(move || { let n = defects().len(); if n == 0 { stack().into_element() } else {
                callout().title(SharedString::from(copy::VI_FOUND().replace("{n}", &n.to_string()))).body(copy::VI_FOUND_BODY()).variant(CalloutVariant::Warning).into_element() } });
            panel().title(copy::VI_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    rows
                )
                .child(
                    found
                )
                .child(
                    text_area().label(copy::VI_NOTE()).placeholder(copy::VI_NOTE_HINT()).max(400).variant(TextAreaVariant::Grow).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::VI_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(VehicleInspectionEvent::Submit(defects(), note.get())))
                )
        })
    })
}
