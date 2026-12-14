//! 1321 DrumKitPads: a drum kit to play by hand: the kit picker, the last hit's velocity, and a pad per drum, four to a row. (compose 39f40aa2)

use ely_nsh_base::{DrumPadEvent, DrumPadVariant, Size, StackVariant, dropdown_menu, drum_pad, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DrumKitPads`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DrumKitPadsProps {
    /// The kit names.
    #[prop(default)]
    pub kits: Prop<Vec<SharedString>>,
    /// The kit loaded.
    #[prop(default)]
    pub kit: Prop<u32>,
    /// The pad names.
    #[prop(default)]
    pub pads: Prop<Vec<SharedString>>,
    /// Rubber or ink pads.
    #[prop(default)]
    pub variant: Prop<DrumKitPadsVariant>,
}

/// The looks of [`DrumKitPads`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DrumKitPadsVariant {
    /// Rubber pads.
    #[default]
    Rubber,
    /// Ink pads.
    Ink,
}

/// What a [`DrumKitPads`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DrumKitPadsEvent {
    /// Another kit was loaded.
    #[args(kit)]
    Kit(u32),
    /// A pad was hit.
    #[args(pad, velocity)]
    Hit(u32, u32),
}

/// a drum kit to play by hand: the kit picker, the last hit's velocity, and a pad per drum, four to a row.
#[component]
pub fn DrumKitPads(props: DrumKitPadsProps, cx: Scope<DrumKitPadsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::DK_KIT()).trigger(copy::DK_PICK()).checked(copy::DK_CHECKED()).items(props.kits).value(props.kit).size(Size::Small).on_change(move |i: &u32| cx.emit(DrumKitPadsEvent::Kit(*i)))
                        )
                        .child(
                            signal_bars().label(copy::DK_VELOCITY()).value(Prop::bind(move || (last.get() * 5 / 127).min(5))).total(5).labels(split(copy::DK_BARS())).size(Size::Small)
                        )
                )
                .child(
                    drum_pad().pads(props.pads).labels(split(copy::DK_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DrumKitPadsVariant::Rubber => DrumPadVariant::Rubber, DrumKitPadsVariant::Ink => DrumPadVariant::Ink }))
                        .on_hit(move |e: &DrumPadEvent| { let DrumPadEvent::Hit(p, v) = e; last.set(*v); cx.emit(DrumKitPadsEvent::Hit(*p, *v)) })
                )
        })
    })
}
