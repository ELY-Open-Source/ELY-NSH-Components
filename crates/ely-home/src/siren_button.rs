//! 1555 SirenButton: the siren: a lamp while it sounds, a key held to sound or stop it, and a line on what it does. (compose 7fde77d6)

use ely_nsh_base::{HoldButtonVariant, LedIndicatorVariant, StackVariant, TextVariant, hold_button, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SirenButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SirenButtonProps {
    /// The siren sounds.
    #[prop(default)]
    pub running: Prop<bool>,
    /// Signal or accent lamp.
    #[prop(default)]
    pub variant: Prop<SirenButtonVariant>,
}

/// The looks of [`SirenButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SirenButtonVariant {
    /// A signal lamp.
    #[default]
    Signal,
    /// An accent lamp.
    Accent,
}

/// What a [`SirenButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SirenButtonEvent {
    /// The siren was sounded or stopped.
    #[args(on)]
    Siren(bool),
}

/// the siren: a lamp while it sounds, a key held to sound or stop it, and a line on what it does.
#[component]
pub fn SirenButton(props: SirenButtonProps, cx: Scope<SirenButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::SB_LABEL()).lit(props.running).on(copy::SB_SOUNDING()).off(copy::SB_QUIET())
                                .variant(Prop::bind(move || match props.variant.get() { SirenButtonVariant::Signal => LedIndicatorVariant::Signal, SirenButtonVariant::Accent => LedIndicatorVariant::Accent }))
                        )
                        .child(
                            hold_button().label(Prop::bind(move || SharedString::from(if props.running.get() { copy::SB_STOP() } else { copy::SB_SOUND() }))).variant(HoldButtonVariant::Emergency)
                                .on_confirm(move || cx.emit(SirenButtonEvent::Siren(!props.running.get())))
                        )
                )
                .child(
                    text().text(copy::SB_NOTE()).variant(TextVariant::Muted)
                )
        })
    })
}
