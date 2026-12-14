//! 2112 EquipmentPaperdoll: what the character wears: a slot for head, chest, hands, legs, feet, weapon, off hand and ring around the portrait, and the gear score they add up to. (compose d6285785)

use ely_nsh_base::{ImageVariant, NumberDisplayVariant, Size, StackVariant, ThumbnailVariant, image, number_display, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EquipmentPaperdoll`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EquipmentPaperdollProps {
    /// The character's portrait.
    #[prop(default)]
    pub portrait: Prop<SharedString>,
    /// The item in each slot; empty for none.
    #[prop(default)]
    pub worn: Prop<Vec<SharedString>>,
    /// Each worn item's picture.
    #[prop(default)]
    pub icons: Prop<Vec<SharedString>>,
    /// The gear score.
    #[prop(default)]
    pub score: Prop<f64>,
    /// Framed or film slots.
    #[prop(default)]
    pub variant: Prop<EquipmentPaperdollVariant>,
}

/// The looks of [`EquipmentPaperdoll`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EquipmentPaperdollVariant {
    /// Framed slots.
    #[default]
    Frame,
    /// Film slots.
    Film,
}

/// What a [`EquipmentPaperdoll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EquipmentPaperdollEvent {
    /// A slot was pressed.
    #[args(slot)]
    Slot(u32),
}

/// what the character wears: a slot for head, chest, hands, legs, feet, weapon, off hand and ring around the portrait, and the gear score they add up to.
#[component]
pub fn EquipmentPaperdoll(props: EquipmentPaperdollProps, cx: Scope<EquipmentPaperdollEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let slots = move |from: usize, to: usize| dynamic(move || stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::EP_SLOTS()).into_iter().enumerate().skip(from).take(to - from).map(move |(i, s)| { let n = i as u32;
              let item = props.worn.with(|w| w.get(i).cloned().unwrap_or_default());
              thumbnail().src(props.icons.with(|c| c.get(i).cloned().unwrap_or_default())).label(if item.is_empty() { s.clone() } else { item }).duration(s).announce(copy::EP_ANNOUNCE()).size(Size::Small)
                .variant(match props.variant.get() { EquipmentPaperdollVariant::Frame => ThumbnailVariant::Frame, EquipmentPaperdollVariant::Film => ThumbnailVariant::Film })
                .on_press(move || cx.emit(EquipmentPaperdollEvent::Slot(n))).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::EP_SCORE()).value(props.score).decimals(0u32).variant(NumberDisplayVariant::Plain).size(Size::Large)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            slots(0, 4)
                        )
                        .child(
                            image().src(props.portrait).alt(copy::EP_PORTRAIT()).fallback(copy::EP_NO_PORTRAIT()).ratio(0.5).variant(ImageVariant::Frame)
                        )
                        .child(
                            slots(4, 8)
                        )
                )
        })
    })
}
