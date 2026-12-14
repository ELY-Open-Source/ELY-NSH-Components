//! 1445 ShutterButton: the shutter key with the shots taken so far and a lamp that lights while the camera is ready. (compose dd463052)

use ely_nsh_base::{CounterVariant, IconGlyph, KeyCapVariant, LedIndicatorVariant, Size, StackVariant, counter, key_cap, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShutterButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShutterButtonProps {
    /// The shots taken so far.
    #[prop(default)]
    pub shots: Prop<u32>,
    /// The camera is ready to shoot.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Primary or outline key.
    #[prop(default)]
    pub variant: Prop<ShutterButtonVariant>,
}

/// The looks of [`ShutterButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShutterButtonVariant {
    /// A primary key.
    #[default]
    Primary,
    /// An outline key.
    Outline,
}

/// What a [`ShutterButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShutterButtonEvent {
    /// The shutter was pressed.
    Shoot,
}

/// the shutter key with the shots taken so far and a lamp that lights while the camera is ready.
#[component]
pub fn ShutterButton(props: ShutterButtonProps, cx: Scope<ShutterButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shots = signal(props.shots.get_untracked());
            effect(move || shots.set(props.shots.get()));
            stack().variant(StackVariant::Row)
                .child(
                    key_cap().label(copy::SH_SHUTTER()).glyph(IconGlyph::Record).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { ShutterButtonVariant::Primary => KeyCapVariant::Primary, ShutterButtonVariant::Outline => KeyCapVariant::Outline }))
                        .on_press(move || { shots.update(|n| *n += 1); cx.emit(ShutterButtonEvent::Shoot) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            counter().label(copy::SH_SHOTS()).value(Prop::bind(move || shots.get())).places(4).variant(CounterVariant::Cells).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::SH_READY()).lit(props.live).on(copy::SH_ON()).off(copy::SH_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
        })
    })
}
