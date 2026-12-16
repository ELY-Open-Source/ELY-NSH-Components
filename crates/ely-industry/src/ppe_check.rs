//! 2270 PpeCheck: the gear check at a zone's door: the zone, each piece of protective equipment to mark as worn, a lamp once all are on, and a key to enter. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, HeadingVariant, LedIndicatorVariant, StackVariant, ToggleChipVariant, button, heading, led_indicator, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PpeCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PpeCheckProps {
    /// The zone.
    #[prop(default)]
    pub zone: Prop<SharedString>,
    /// Each piece the zone needs.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Accent or ink chips.
    #[prop(default)]
    pub variant: Prop<PpeCheckVariant>,
}

/// The looks of [`PpeCheck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PpeCheckVariant {
    /// Accent chips.
    #[default]
    Accent,
    /// Ink chips.
    Ink,
}

/// What a [`PpeCheck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PpeCheckEvent {
    /// Entry was asked for.
    Enter,
}

/// the gear check at a zone's door: the zone, each piece of protective equipment to mark as worn, a lamp once all are on, and a key to enter.
#[component]
pub fn PpeCheck(props: PpeCheckProps, cx: Scope<PpeCheckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let worn = signal(Vec::<u32>::new());
            let ready = move || worn.with(|w| w.len()) >= props.items.with(|i| i.len());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.zone).variant(HeadingVariant::Section)
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Row).children(props.items.get().into_iter().enumerate().map(move |(i, n)| { let k = i as u32;
                        toggle_chip().label(n).pressed(Prop::bind(move || worn.with(|w| w.contains(&k))))
                        .variant(match props.variant.get() { PpeCheckVariant::Accent => ToggleChipVariant::Accent, PpeCheckVariant::Ink => ToggleChipVariant::Ink })
                        .on_change(move |on: &bool| worn.update(|w| { w.retain(|x| *x != k); if *on { w.push(k) } })).into_element() }).collect::<Vec<_>>()))
                )
                .child(
                    led_indicator().label(copy::PP_READY()).lit(Prop::bind(ready)).on(copy::PP_ALL_ON()).off(copy::PP_MISSING()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    button().label(copy::PP_ENTER()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !ready())).on_press(move || cx.emit(PpeCheckEvent::Enter))
                )
        })
    })
}
