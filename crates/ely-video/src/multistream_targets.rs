//! 1492 MultistreamTargets: the platforms the stream goes to: a switch and a state dot for each, and a key to add another. (compose dd463052)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, StatusDotVariant, SwitchVariant, button, stack, status_dot, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MultistreamTargets`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MultistreamTargetsProps {
    /// The platforms.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The platforms switched on, by index.
    #[prop(default)]
    pub on: Prop<Vec<u32>>,
    /// Each platform: 0 sending, 1 connecting, 2 failing, 3 off.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Fill or dot switches.
    #[prop(default)]
    pub variant: Prop<MultistreamTargetsVariant>,
}

/// The looks of [`MultistreamTargets`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MultistreamTargetsVariant {
    /// Filled switches.
    #[default]
    Fill,
    /// Dot switches.
    Dot,
}

/// What a [`MultistreamTargets`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MultistreamTargetsEvent {
    /// A platform was switched.
    #[args(target, on)]
    Toggle(u32, bool),
    /// Add was pressed.
    Add,
}

/// the platforms the stream goes to: a switch and a state dot for each, and a key to add another.
#[component]
pub fn MultistreamTargets(props: MultistreamTargetsProps, cx: Scope<MultistreamTargetsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { MultistreamTargetsVariant::Fill => SwitchVariant::Fill, MultistreamTargetsVariant::Dot => SwitchVariant::Dot };
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.targets.get().into_iter().enumerate().map(move |(i, n)| { let at = i as u32; let state = props.states.with(|s| s.get(i).copied().unwrap_or(3));
              stack().variant(StackVariant::Row)
                .child(switch().label(n).on(copy::MT_ON()).off(copy::MT_OFF()).checked(props.on.with(|o| o.contains(&at))).variant(Prop::bind(look)).size(Size::Small).on_change(move |v: &bool| cx.emit(MultistreamTargetsEvent::Toggle(at, *v))))
                .child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::MT_STATES()).into_iter().nth(state as usize).unwrap_or_default())).variant(match state { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }).size(Size::Small))
                .into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    rows
                )
                .child(
                    button().label(copy::MT_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(MultistreamTargetsEvent::Add))
                )
        })
    })
}
