//! 2495 LicensePlateHits: number plate hits from the road cameras: how many are new, each hit with camera, time and watch list, and the chosen hit's photo with a dispatch key. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, IndicatorVariant, Size, StackVariant, ThumbnailVariant, button, indicator, list, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LicensePlateHits`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LicensePlateHitsProps {
    /// The plates read.
    #[prop(default)]
    pub plates: Prop<Vec<SharedString>>,
    /// Each hit's camera, time and watch list.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each hit's photo.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// A framed or film photo.
    #[prop(default)]
    pub variant: Prop<LicensePlateHitsVariant>,
}

/// The looks of [`LicensePlateHits`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LicensePlateHitsVariant {
    /// A framed photo.
    #[default]
    Frame,
    /// A film photo.
    Film,
}

/// What a [`LicensePlateHits`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LicensePlateHitsEvent {
    /// A unit was sent for a hit.
    #[args(hit)]
    Dispatch(u32),
}

/// number plate hits from the road cameras: how many are new, each hit with camera, time and watch list, and the chosen hit's photo with a dispatch key.
#[component]
pub fn LicensePlateHits(props: LicensePlateHitsProps, cx: Scope<LicensePlateHitsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    indicator().label(copy::LP_HITS()).count(Prop::bind(move || props.plates.with(|p| p.len() as u32))).max(99).announce(copy::LP_HITS_SAY()).variant(IndicatorVariant::Count)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            list().label(copy::LP_LIST()).items(props.plates).descriptions(props.lines).empty(copy::LP_NONE()).size(Size::Small).on_select(move |i: &u32| at.set(*i as usize))
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    thumbnail().src(Prop::bind(move || props.photos.with(|p| cell(p, at.get())))).label(Prop::bind(move || props.plates.with(|p| cell(p, at.get())))).selected(true).announce(copy::LP_PHOTO()).size(Size::Large)
                                        .variant(Prop::bind(move || match props.variant.get() { LicensePlateHitsVariant::Frame => ThumbnailVariant::Frame, LicensePlateHitsVariant::Film => ThumbnailVariant::Film }))
                                )
                                .child(
                                    button().label(copy::LP_SEND()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LicensePlateHitsEvent::Dispatch(at.get() as u32)))
                                )
                        )
                )
        })
    })
}
