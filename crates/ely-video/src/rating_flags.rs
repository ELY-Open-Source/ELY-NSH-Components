//! 1433 RatingFlags: a clip's star rating and its flag: none, pick or reject. (compose dd463052)

use ely_nsh_base::{RatingVariant, Size, StackVariant, rating, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RatingFlags`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RatingFlagsProps {
    /// The stars lit, 0 to 5.
    #[prop(default)]
    pub stars: Prop<u32>,
    /// The flag: 0 none, 1 pick, 2 reject.
    #[prop(default)]
    pub flag: Prop<u32>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<RatingFlagsVariant>,
}

/// The looks of [`RatingFlags`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RatingFlagsVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`RatingFlags`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RatingFlagsEvent {
    /// The rating changed.
    #[args(stars)]
    Rate(u32),
    /// The flag changed.
    #[args(flag)]
    Flag(u32),
}

/// a clip's star rating and its flag: none, pick or reject.
#[component]
pub fn RatingFlags(props: RatingFlagsProps, cx: Scope<RatingFlagsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    rating().label(copy::RF_RATING()).value(props.stars).total(5).step(copy::RF_STEP()).format(copy::RF_FORMAT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RatingFlagsVariant::Pads => RatingVariant::Pads, RatingFlagsVariant::Bars => RatingVariant::Bars }))
                        .on_change(move |n: &u32| cx.emit(RatingFlagsEvent::Rate(*n)))
                )
                .child(
                    segmented_control().label(copy::RF_FLAG()).items(split(copy::RF_FLAGS())).value(props.flag).size(Size::Small).on_change(move |i: &u32| cx.emit(RatingFlagsEvent::Flag(*i)))
                )
        })
    })
}
