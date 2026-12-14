//! 1403 JklControls: the J, K and L keys for shuttling: back faster, stop, on faster, with the speed shown. (compose dd463052)

use ely_nsh_base::{KeyCapVariant, NumberDisplayVariant, StackVariant, key_cap, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`JklControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct JklControlsProps {
    /// The shuttle speed now; minus plays back.
    #[prop(default)]
    pub speed: Prop<f64>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<JklControlsVariant>,
}

/// The looks of [`JklControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum JklControlsVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`JklControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum JklControlsEvent {
    /// The shuttle speed changed.
    #[args(speed)]
    Shuttle(f64),
}

/// the J, K and L keys for shuttling: back faster, stop, on faster, with the speed shown.
#[component]
pub fn JklControls(props: JklControlsProps, cx: Scope<JklControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let speed = signal(props.speed.get_untracked());
            effect(move || speed.set(props.speed.get()));
            let push = move |k: usize| { let s = speed.get(); let n = match k { 0 => if s >= 0.0 { -1.0 } else { (s * 2.0).max(-8.0) }, 1 => 0.0, _ => if s <= 0.0 { 1.0 } else { (s * 2.0).min(8.0) } }; speed.set(n); cx.emit(JklControlsEvent::Shuttle(n)) };
            let look = move || match props.variant.get() { JklControlsVariant::Outline => KeyCapVariant::Outline, JklControlsVariant::Primary => KeyCapVariant::Primary };
            let keys = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::JK_KEYS()).into_iter().enumerate().map(move |(i, k)| key_cap().label(SharedString::from(k)).variant(Prop::bind(look)).on_press(move || push(i)).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    keys
                )
                .child(
                    number_display().label(copy::JK_SPEED()).value(Prop::bind(move || speed.get())).decimals(0).unit(copy::JK_UNIT()).variant(NumberDisplayVariant::Delta)
                )
        })
    })
}
