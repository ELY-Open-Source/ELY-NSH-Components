//! 2019 VisibilitySelector: who can see a video: public, unlisted, members or private as cards with what each means, and for members the tier needed. (compose 91068e5b)

use ely_nsh_base::{RadioGroupVariant, SelectItem, SelectVariant, Size, StackVariant, radio_group, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VisibilitySelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisibilitySelectorProps {
    /// The choice: 0 public, 1 unlisted, 2 members, 3 private.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The member tiers.
    #[prop(default)]
    pub tiers: Prop<Vec<SharedString>>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<VisibilitySelectorVariant>,
}

/// The looks of [`VisibilitySelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisibilitySelectorVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`VisibilitySelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisibilitySelectorEvent {
    /// The visibility changed.
    #[args(visibility)]
    Change(u32),
    /// The member tier changed.
    #[args(tier)]
    Tier(String),
}

/// who can see a video: public, unlisted, members or private as cards with what each means, and for members the tier needed.
#[component]
pub fn VisibilitySelector(props: VisibilitySelectorProps, cx: Scope<VisibilitySelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(props.value.get_untracked());
            effect(move || pick.set(props.value.get()));
            let tier = dynamic(move || if pick.get() == 2 {
              select().label(copy::VS_TIER()).placeholder(copy::VS_TIER_HINT()).clear("").size(Size::Small).variant(SelectVariant::Outline)
                .items(props.tiers.get().into_iter().map(|t| SelectItem::new(t.to_string(), t)).collect::<Vec<_>>())
                .on_change(move |v: &String| cx.emit(VisibilitySelectorEvent::Tier(v.clone()))).into_element()
            } else { stack().variant(StackVariant::Column).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::VS_LABEL()).items(split(copy::VS_OPTIONS())).hints(split(copy::VS_HINTS())).value(Prop::bind(move || pick.get()))
                        .variant(Prop::bind(move || match props.variant.get() { VisibilitySelectorVariant::Card => RadioGroupVariant::Card, VisibilitySelectorVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| { pick.set(*i); cx.emit(VisibilitySelectorEvent::Change(*i)) })
                )
                .child(
                    tier
                )
        })
    })
}
