//! 0737 ReturnsInspection: inspecting a return: the item's photo, its condition and what happens to it picked from options, a note, and the verdict recorded. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, ImageVariant, PanelVariant, RadioGroupVariant, TextAreaVariant, button, image, panel, radio_group, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReturnsInspection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReturnsInspectionProps {
    /// The returned item's photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// What came back.
    #[prop(default)]
    pub item: Prop<SharedString>,
    /// Condition rows or cards.
    #[prop(default)]
    pub variant: Prop<ReturnsInspectionVariant>,
}

/// The looks of [`ReturnsInspection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReturnsInspectionVariant {
    /// Condition rows.
    #[default]
    List,
    /// Condition cards.
    Card,
}

/// What a [`ReturnsInspection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReturnsInspectionEvent {
    /// The verdict was recorded.
    #[args(condition, disposition, note)]
    Record(u32, u32, String),
}

/// inspecting a return: the item's photo, its condition and what happens to it picked from options, a note, and the verdict recorded.
#[component]
pub fn ReturnsInspection(props: ReturnsInspectionProps, cx: Scope<ReturnsInspectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let condition = signal(0u32);
            let fate = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.item).variant(PanelVariant::Ruled)
                .child(
                    image().src(props.photo).alt(props.item).fallback(copy::RI_NO_PHOTO()).ratio(1.33).variant(ImageVariant::Plate)
                )
                .child(
                    radio_group().label(copy::RI_CONDITION()).items(split(copy::RI_CONDITIONS())).value(Prop::bind(move || condition.get())).on_change(move |i: &u32| condition.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { ReturnsInspectionVariant::List => RadioGroupVariant::List, ReturnsInspectionVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    segmented_control().label(copy::RI_FATE()).items(split(copy::RI_FATES())).value(Prop::bind(move || fate.get())).on_change(move |i: &u32| fate.set(*i))
                )
                .child(
                    text_area().label(copy::RI_NOTE()).placeholder(copy::RI_NOTE_HINT()).max(300).variant(TextAreaVariant::Fixed).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::RI_RECORD()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ReturnsInspectionEvent::Record(condition.get(), fate.get(), note.get())))
                )
        })
    })
}
