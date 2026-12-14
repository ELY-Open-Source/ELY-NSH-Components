//! 1300 BusRouting: which tracks feed which buses: a patch bay of track outputs to bus inputs, and a line counting the patches. (compose 39f40aa2)

use ely_nsh_base::{PatchBayEvent, PatchBayVariant, Size, StackVariant, TextVariant, patch_bay, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BusRouting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BusRoutingProps {
    /// The track outputs.
    #[prop(default)]
    pub tracks: Prop<Vec<SharedString>>,
    /// The bus inputs.
    #[prop(default)]
    pub buses: Prop<Vec<SharedString>>,
    /// The patches as flat track and bus pairs.
    #[prop(default)]
    pub patches: Prop<Vec<u32>>,
    /// Bone or ink bay.
    #[prop(default)]
    pub variant: Prop<BusRoutingVariant>,
}

/// The looks of [`BusRouting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BusRoutingVariant {
    /// A bone bay.
    #[default]
    Bone,
    /// An ink bay.
    Ink,
}

/// What a [`BusRouting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BusRoutingEvent {
    /// A track was sent to a bus.
    #[args(track, bus)]
    Patch(u32, u32),
    /// A bus input was cleared.
    #[args(bus)]
    Unpatch(u32),
    /// Every patch was cleared.
    Clear,
}

/// which tracks feed which buses: a patch bay of track outputs to bus inputs, and a line counting the patches.
#[component]
pub fn BusRouting(props: BusRoutingProps, cx: Scope<BusRoutingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pairs = signal(props.patches.with_untracked(|p| p.len() as u32 / 2));
            stack().variant(StackVariant::Column)
                .child(
                    patch_bay().label(copy::BR_BAY()).outputs(props.tracks).inputs(props.buses).values(props.patches).labels(split(copy::BR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { BusRoutingVariant::Bone => PatchBayVariant::Bone, BusRoutingVariant::Ink => PatchBayVariant::Ink }))
                        .on_patch(move |e: &PatchBayEvent| if let PatchBayEvent::Patch(a, b) = e { pairs.update(|n| *n += 1); cx.emit(BusRoutingEvent::Patch(*a, *b)) })
                        .on_unpatch(move |i: &u32| { pairs.update(|n| *n = n.saturating_sub(1)); cx.emit(BusRoutingEvent::Unpatch(*i)) })
                        .on_clear(move || { pairs.set(0); cx.emit(BusRoutingEvent::Clear) })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::BR_COUNT().replace("{n}", &pairs.get().to_string()))))
                )
        })
    })
}
