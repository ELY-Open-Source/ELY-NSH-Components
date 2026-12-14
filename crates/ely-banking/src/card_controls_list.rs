//! 0519 CardControlsList: where a card works: online, contactless, cash machines, abroad and magnetic stripe, each switched on its own line. (compose 4b766c6f)

use ely_nsh_base::{FieldSetVariant, Size, StackVariant, SwitchVariant, field_set, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardControlsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardControlsListProps {
    /// The controls switched on, by index.
    #[prop(default)]
    pub on: Prop<Vec<u32>>,
    /// Framed or railed set.
    #[prop(default)]
    pub variant: Prop<CardControlsListVariant>,
    /// The switches' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CardControlsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardControlsListVariant {
    /// A framed set.
    #[default]
    Frame,
    /// A railed set.
    Rail,
}

/// What a [`CardControlsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardControlsListEvent {
    /// A control was switched.
    #[args(control, on)]
    Change(u32, bool),
}

/// where a card works: online, contactless, cash machines, abroad and magnetic stripe, each switched on its own line.
#[component]
pub fn CardControlsList(props: CardControlsListProps, cx: Scope<CardControlsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hints = ely_nsh_base::copy::parts(copy::CC_HINTS()).into_iter().collect::<Vec<_>>();
            let switches = dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::CC_NAMES()).into_iter().enumerate().map(|(i, name)| switch().label(name)
                .hint(hints.get(i).cloned().unwrap_or_default()).on(copy::CC_ON()).off(copy::CC_OFF()).size(props.size).variant(SwitchVariant::Fill)
                .checked(props.on.with(|o| o.contains(&(i as u32))))
                .on_change(move |v: &bool| cx.emit(CardControlsListEvent::Change(i as u32, *v))))).into_element());
            field_set().legend(copy::CC_TITLE()).note(copy::CC_NOTE())
                .variant(Prop::bind(move || match props.variant.get() { CardControlsListVariant::Frame => FieldSetVariant::Frame, CardControlsListVariant::Rail => FieldSetVariant::Rail }))
                .child(
                    switches
                )
        })
    })
}
