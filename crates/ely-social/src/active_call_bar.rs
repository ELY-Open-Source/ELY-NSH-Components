//! 1921 ActiveCallBar: the bar that holds a call while you look elsewhere: a live lamp, who you are with and for how long, a press that returns to the call, and an end key. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CodeVariant, IconButtonVariant, IconGlyph, LedIndicatorVariant, Size, StackVariant, button, code, icon_button, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ActiveCallBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ActiveCallBarProps {
    /// Who the call is with.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How long the call has run.
    #[prop(default)]
    pub seconds: Prop<u32>,
    /// A primary or accent bar.
    #[prop(default)]
    pub variant: Prop<ActiveCallBarVariant>,
}

/// The looks of [`ActiveCallBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ActiveCallBarVariant {
    /// A primary bar.
    #[default]
    Primary,
    /// An accent bar.
    Accent,
}

/// What a [`ActiveCallBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActiveCallBarEvent {
    /// The call was brought back.
    Return,
    /// The call was ended.
    End,
}

/// the bar that holds a call while you look elsewhere: a live lamp, who you are with and for how long, a press that returns to the call, and an end key.
#[component]
pub fn ActiveCallBar(props: ActiveCallBarProps, cx: Scope<ActiveCallBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::AC_LIVE()).lit(true).on(copy::AC_ON()).off(copy::AC_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
                .child(
                    button().size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(copy::AC_RETURN().replace("{name}", &props.name.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { ActiveCallBarVariant::Primary => ButtonVariant::Primary, ActiveCallBarVariant::Accent => ButtonVariant::Accent }))
                        .on_press(move || cx.emit(ActiveCallBarEvent::Return))
                )
                .child(
                    code().variant(CodeVariant::Ink).text(Prop::bind(move || { let s = props.seconds.get(); SharedString::from(format!("{:02}:{:02}", s / 60, s % 60)) }))
                )
                .child(
                    icon_button().glyph(IconGlyph::Hangup).label(copy::AC_END()).variant(IconButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(ActiveCallBarEvent::End))
                )
        })
    })
}
