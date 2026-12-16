//! 2475 VmsBoard: a roadside message sign: the sign to set, the preset messages to pick from, a dot matrix preview, and a key to publish. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, DotMatrixDisplayVariant, SegmentedNavVariant, Size, StackVariant, button, dot_matrix_display, radio_group, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VmsBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VmsBoardProps {
    /// The signs.
    #[prop(default)]
    pub signs: Prop<Vec<SharedString>>,
    /// The preset messages: capitals, digits and `. - : / % +`.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<VmsBoardVariant>,
}

/// The looks of [`VmsBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VmsBoardVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// What a [`VmsBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VmsBoardEvent {
    /// A message was published.
    #[args(sign, message)]
    Publish(u32, u32),
}

/// a roadside message sign: the sign to set, the preset messages to pick from, a dot matrix preview, and a key to publish.
#[component]
pub fn VmsBoard(props: VmsBoardProps, cx: Scope<VmsBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sign = signal(0u32);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::VB_SIGNS()).items(props.signs).current(Prop::bind(move || sign.get())).variant(SegmentedNavVariant::Strip).on_change(move |i: &u32| sign.set(*i))
                )
                .child(
                    radio_group().label(copy::VB_PRESETS()).items(props.messages).value(Prop::bind(move || pick.get())).size(Size::Small).on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    dot_matrix_display().label(copy::VB_PREVIEW()).messages(props.messages).value(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { VmsBoardVariant::Ink => DotMatrixDisplayVariant::Ink, VmsBoardVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    button().label(copy::VB_PUBLISH()).variant(ButtonVariant::Primary).on_press(move || cx.emit(VmsBoardEvent::Publish(sign.get(), pick.get())))
                )
        })
    })
}
