//! 1982 QualitySelector: the picture quality: auto and each resolution as cards with the data an hour costs and a tag for HD and 4K, the playing one marked. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, RadioGroupVariant, Size, StackVariant, TagVariant, caption, radio_group, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QualitySelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QualitySelectorProps {
    /// The resolutions, auto first.
    #[prop(default)]
    pub qualities: Prop<Vec<SharedString>>,
    /// The data an hour of each costs.
    #[prop(default)]
    pub costs: Prop<Vec<SharedString>>,
    /// Each one's tag.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The chosen one.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<QualitySelectorVariant>,
}

/// The looks of [`QualitySelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QualitySelectorVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`QualitySelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QualitySelectorEvent {
    /// The quality changed.
    #[args(quality)]
    Change(u32),
}

/// the picture quality: auto and each resolution as cards with the data an hour costs and a tag for HD and 4K, the playing one marked.
#[component]
pub fn QualitySelector(props: QualitySelectorProps, cx: Scope<QualitySelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            let pick = move |v: Prop<Vec<SharedString>>| move || v.with(|l| l.get(at.get() as usize).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::QS_LABEL()).items(props.qualities).hints(props.costs).meta(props.tags).value(Prop::bind(move || at.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { QualitySelectorVariant::Card => RadioGroupVariant::Card, QualitySelectorVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(QualitySelectorEvent::Change(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            tag().label(Prop::bind(pick(props.qualities))).variant(TagVariant::Ink).size(Size::Small)
                        )
                        .child(
                            caption().text(Prop::bind(pick(props.costs))).variant(CaptionVariant::Note)
                        )
                )
        })
    })
}
