//! 0770 YardMap: the yard's parking slots as a grid of cards, each with the trailer parked in it or free, a slot picked to move a trailer there. (compose ad5a89da)

use ely_nsh_base::{CardGridVariant, MonoReadoutVariant, StackVariant, TextVariant, card_grid, mono_readout, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`YardMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct YardMapProps {
    /// The slots.
    #[prop(default)]
    pub slots: Prop<Vec<SharedString>>,
    /// The trailer in each slot; empty for free.
    #[prop(default)]
    pub trailers: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<YardMapVariant>,
}

/// The looks of [`YardMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum YardMapVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`YardMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum YardMapEvent {
    /// A slot was picked.
    #[args(slot)]
    Select(u32),
}

/// the yard's parking slots as a grid of cards, each with the trailer parked in it or free, a slot picked to move a trailer there.
#[component]
pub fn YardMap(props: YardMapProps, cx: Scope<YardMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let free = move || props.trailers.with(|t| t.iter().filter(|x| x.is_empty()).count());
            let named = dynamic(move || match picked.get() {
                Some(i) => text().text(SharedString::from(copy::YM_PICKED().replace("{slot}", &props.slots.with(|s| s.get(i as usize).cloned().unwrap_or_default())))).variant(TextVariant::Card).into_element(),
                None => text().text(copy::YM_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(copy::YM_FREE()).value(Prop::bind(move || SharedString::from(free().to_string()))).unit(copy::YM_SLOTS()).variant(MonoReadoutVariant::Lcd)
                )
                .child(
                    card_grid().label(copy::YM_LABEL()).titles(props.slots)
                        .meta(Prop::bind(move || props.trailers.get().into_iter().map(|t| if t.is_empty() { SharedString::from(copy::YM_EMPTY()) } else { t }).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { YardMapVariant::Grid => CardGridVariant::Grid, YardMapVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| { picked.set(Some(*i)); cx.emit(YardMapEvent::Select(*i)) })
                )
                .child(
                    named
                )
        })
    })
}
