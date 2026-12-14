//! 1939 WhoCanSee: who may see something: public, friends, close friends, only you or chosen people, and the chosen people as tags when it is them. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, RadioGroupVariant, StackVariant, TagInputVariant, caption, radio_group, stack, tag_input};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WhoCanSee`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WhoCanSeeProps {
    /// 0 public, 1 friends, 2 close friends, 3 only you, 4 chosen people.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The chosen people.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<WhoCanSeeVariant>,
}

/// The looks of [`WhoCanSee`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WhoCanSeeVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`WhoCanSee`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WhoCanSeeEvent {
    /// The audience changed.
    #[args(audience)]
    Change(u32),
    /// A person was chosen.
    #[args(person)]
    Add(String),
    /// A person was taken off.
    #[args(person)]
    Remove(u32),
}

/// who may see something: public, friends, close friends, only you or chosen people, and the chosen people as tags when it is them.
#[component]
pub fn WhoCanSee(props: WhoCanSeeProps, cx: Scope<WhoCanSeeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            let chosen = dynamic(move || if at.get() == 4 { tag_input().label(copy::WC_PEOPLE()).tags(props.people.get()).add(copy::WC_ADD()).placeholder(copy::WC_FIND()).remove(copy::WC_REMOVE()).variant(TagInputVariant::Outline)
              .on_add(move |v: &String| cx.emit(WhoCanSeeEvent::Add(v.clone()))).on_remove(move |i: &u32| cx.emit(WhoCanSeeEvent::Remove(*i))).into_element() } else { caption().text(copy::WC_NOTE()).variant(CaptionVariant::Note).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::WC_LABEL()).items(split(copy::WC_AUDIENCES())).hints(split(copy::WC_HINTS())).value(at)
                        .variant(Prop::bind(move || match props.variant.get() { WhoCanSeeVariant::List => RadioGroupVariant::List, WhoCanSeeVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(WhoCanSeeEvent::Change(*i)) })
                )
                .child(
                    chosen
                )
        })
    })
}
