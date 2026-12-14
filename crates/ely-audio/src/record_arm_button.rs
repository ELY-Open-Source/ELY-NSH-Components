//! 1286 RecordArmButton: arming a track to record: the arm key with its state word, a lamp lit while armed, and the input the track records from. (compose 39f40aa2)

use ely_nsh_base::{LedIndicatorVariant, Size, StackVariant, TextVariant, led_indicator, power_toggle, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecordArmButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecordArmButtonProps {
    /// The track name.
    #[prop(default)]
    pub track: Prop<SharedString>,
    /// The input it records from.
    #[prop(default)]
    pub input: Prop<SharedString>,
    /// Armed.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Accent or signal lamp.
    #[prop(default)]
    pub variant: Prop<RecordArmButtonVariant>,
}

/// The looks of [`RecordArmButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecordArmButtonVariant {
    /// An accent lamp.
    #[default]
    Accent,
    /// A signal lamp.
    Signal,
}

/// What a [`RecordArmButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecordArmButtonEvent {
    /// The key was pressed.
    #[args(on)]
    Arm(bool),
}

/// arming a track to record: the arm key with its state word, a lamp lit while armed, and the input the track records from.
#[component]
pub fn RecordArmButton(props: RecordArmButtonProps, cx: Scope<RecordArmButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            let input = move || SharedString::from(copy::RA_INPUT().replace("{input}", &props.input.get()));
            stack().variant(StackVariant::Row)
                .child(
                    power_toggle().label(Prop::bind(move || SharedString::from(copy::RA_ARM().replace("{track}", &props.track.get())))).on(copy::RA_ON()).off(copy::RA_OFF()).checked(Prop::bind(move || on.get())).size(Size::Small)
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(RecordArmButtonEvent::Arm(*v)) })
                )
                .child(
                    led_indicator().label(props.track).lit(Prop::bind(move || on.get())).on(copy::RA_LIT()).off(copy::RA_DARK()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RecordArmButtonVariant::Accent => LedIndicatorVariant::Accent, RecordArmButtonVariant::Signal => LedIndicatorVariant::Signal }))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(input))
                )
        })
    })
}
