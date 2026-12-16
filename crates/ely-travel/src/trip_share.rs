//! 1739 TripShare: sharing the ride live: a switch to share, who sees it, and a sheet with the link and where to send it. (compose cd2e5442)

use ely_nsh_base::{AvatarGroupVariant, ShareSheetVariant, StackVariant, SwitchVariant, avatar_group, share_sheet, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripShare`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripShareProps {
    /// The ride is shared.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Who sees it.
    #[prop(default)]
    pub contacts: Prop<Vec<SharedString>>,
    /// The live link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// The share sheet is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// A sheet or inline targets.
    #[prop(default)]
    pub variant: Prop<TripShareVariant>,
}

/// The looks of [`TripShare`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripShareVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Inline targets.
    Inline,
}

/// What a [`TripShare`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripShareEvent {
    /// Sharing was switched.
    #[args(on)]
    Change(bool),
    /// A target was pressed.
    #[args(target)]
    Share(u32),
    /// The sheet was closed.
    Close,
}

/// sharing the ride live: a switch to share, who sees it, and a sheet with the link and where to send it.
#[component]
pub fn TripShare(props: TripShareProps, cx: Scope<TripShareEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::TS_LABEL()).hint(copy::TS_HINT()).on(copy::TS_ON()).off(copy::TS_OFF()).checked(props.checked).variant(SwitchVariant::Dot)
                        .on_change(move |v: &bool| cx.emit(TripShareEvent::Change(*v)))
                )
                .child(
                    avatar_group().names(props.contacts).label(copy::TS_SEES()).max(4u32).overflow(copy::TS_MORE()).more(copy::TS_ALL()).variant(AvatarGroupVariant::Row)
                )
                .child(
                    share_sheet().title(copy::TS_TITLE()).open(props.open).targets(split(copy::TS_TARGETS())).link(props.link).labels(split(copy::TS_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { TripShareVariant::Sheet => ShareSheetVariant::Sheet, TripShareVariant::Inline => ShareSheetVariant::Inline }))
                        .on_share(move |i: &u32| cx.emit(TripShareEvent::Share(*i))).on_close(move || cx.emit(TripShareEvent::Close))
                )
        })
    })
}
