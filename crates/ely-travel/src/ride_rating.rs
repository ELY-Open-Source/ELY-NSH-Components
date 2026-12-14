//! 1741 RideRating: rating the ride: five pads to light, chips for what went well, a note, and a key to send. (compose f117ead0)

use ely_nsh_base::{ChipSelectVariant, FormVariant, RatingVariant, Size, TextAreaVariant, chip_select, form, rating, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RideRating`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RideRatingProps {
    /// Pads lit, 0 to 5.
    #[prop(default)]
    pub value: Prop<u32>,
    /// The chips chosen.
    #[prop(default)]
    pub praise: Prop<Vec<SharedString>>,
    /// Pads or bars.
    #[prop(default)]
    pub variant: Prop<RideRatingVariant>,
}

/// The looks of [`RideRating`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RideRatingVariant {
    /// Pads.
    #[default]
    Pads,
    /// Rising bars.
    Bars,
}

/// What a [`RideRating`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RideRatingEvent {
    /// The rating changed.
    #[args(stars)]
    Rate(u32),
    /// Send was pressed with the chosen chips.
    #[args(praise)]
    Send(Vec<String>),
}

/// rating the ride: five pads to light, chips for what went well, a note, and a key to send.
#[component]
pub fn RideRating(props: RideRatingProps, cx: Scope<RideRatingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let chosen = signal(props.praise.get_untracked().iter().map(|s| s.to_string()).collect::<Vec<String>>());
            effect(move || chosen.set(props.praise.get().iter().map(|s| s.to_string()).collect::<Vec<String>>()));
            form().title(copy::RA_TITLE()).submit(copy::RA_SEND()).reset(copy::RA_CLEAR()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(RideRatingEvent::Send(chosen.get_untracked())))
                .child(
                    rating().label(copy::RA_STARS()).value(props.value).total(5u32).step(copy::RA_STEP()).format(copy::RA_FORMAT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { RideRatingVariant::Pads => RatingVariant::Pads, RideRatingVariant::Bars => RatingVariant::Bars }))
                        .on_change(move |n: &u32| cx.emit(RideRatingEvent::Rate(*n)))
                )
                .child(
                    chip_select().label(copy::RA_PRAISE()).items(split(copy::RA_CHIPS())).value(props.praise).variant(ChipSelectVariant::Accent)
                        .on_change(move |v: &Vec<String>| chosen.set(v.clone()))
                )
                .child(
                    text_area().label(copy::RA_NOTE()).placeholder(copy::RA_NOTE_HINT()).max(200u32).variant(TextAreaVariant::Grow)
                )
        })
    })
}
