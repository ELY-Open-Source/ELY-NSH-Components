//! 1914 AnnouncementPin: an announcement pinned over a group: who pinned it and when, the notice on its banner, a key to read it in full and one to dismiss it. (compose 514165b9)

use ely_nsh_base::{BannerVariant, CaptionVariant, IconGlyph, IconVariant, Size, StackVariant, banner, caption, icon, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnnouncementPin`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnnouncementPinProps {
    /// The announcement.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Who pinned it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was pinned.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// An info or warning banner.
    #[prop(default)]
    pub variant: Prop<AnnouncementPinVariant>,
}

/// The looks of [`AnnouncementPin`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnnouncementPinVariant {
    /// An info banner.
    #[default]
    Info,
    /// A warning banner.
    Warning,
}

/// What a [`AnnouncementPin`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnnouncementPinEvent {
    /// The announcement was opened.
    Open,
    /// The banner was dismissed.
    Dismiss,
}

/// an announcement pinned over a group: who pinned it and when, the notice on its banner, a key to read it in full and one to dismiss it.
#[component]
pub fn AnnouncementPin(props: AnnouncementPinProps, cx: Scope<AnnouncementPinEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Pin).variant(IconVariant::Accent).size(Size::Small)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::AP_BY().replace("{name}", &props.author.get()).replace("{time}", &props.time.get()))))
                        )
                )
                .child(
                    banner().message(props.message).action(copy::AP_READ()).dismiss(copy::AP_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { AnnouncementPinVariant::Info => BannerVariant::Info, AnnouncementPinVariant::Warning => BannerVariant::Warning }))
                        .on_action(move || cx.emit(AnnouncementPinEvent::Open))
                        .on_dismiss(move || cx.emit(AnnouncementPinEvent::Dismiss))
                )
        })
    })
}
