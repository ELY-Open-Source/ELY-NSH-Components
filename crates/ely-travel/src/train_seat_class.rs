//! 1799 TrainSeatClass: the class to travel in: a segment per class, what the chosen class includes as an index, and what it costs. (compose cd2e5442)

use ely_nsh_base::{ListVariant, SegmentedControlVariant, SilkscreenLabelVariant, StackVariant, TextVariant, list, segmented_control, silkscreen_label, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrainSeatClass`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrainSeatClassProps {
    /// The classes.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// What each class includes.
    #[prop(default)]
    pub perks: Prop<Vec<Vec<SharedString>>>,
    /// Each class's fare, as shown.
    #[prop(default)]
    pub fares: Prop<Vec<SharedString>>,
    /// The class chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Outline or solid segments.
    #[prop(default)]
    pub variant: Prop<TrainSeatClassVariant>,
}

/// The looks of [`TrainSeatClass`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrainSeatClassVariant {
    /// Outline segments.
    #[default]
    Outline,
    /// Solid segments.
    Solid,
}

/// What a [`TrainSeatClass`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrainSeatClassEvent {
    /// Another class was chosen.
    #[args(class_index)]
    Change(u32),
}

/// the class to travel in: a segment per class, what the chosen class includes as an index, and what it costs.
#[component]
pub fn TrainSeatClass(props: TrainSeatClassProps, cx: Scope<TrainSeatClassEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(props.value.get_untracked());
            effect(move || pick.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::TC_LABEL()).items(props.classes).value(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { TrainSeatClassVariant::Outline => SegmentedControlVariant::Outline, TrainSeatClassVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| { pick.set(*i); cx.emit(TrainSeatClassEvent::Change(*i)) })
                )
                .child(
                    list().label(copy::TC_INCLUDES()).items(Prop::bind(move || props.perks.with(|p| p.get(pick.get() as usize).cloned().unwrap_or_default()))).empty(copy::TC_NONE()).variant(ListVariant::Index)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            silkscreen_label().text(copy::TC_FARE()).variant(SilkscreenLabelVariant::Rule)
                        )
                        .child(
                            text().text(Prop::bind(move || props.fares.with(|f| f.get(pick.get() as usize).cloned().unwrap_or_default()))).variant(TextVariant::Body)
                        )
                )
        })
    })
}
