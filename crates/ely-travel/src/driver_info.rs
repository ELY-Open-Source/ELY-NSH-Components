//! 1736 DriverInfo: who is driving: the photo, a line about them, their rating, trips and years, and keys to message or call. (compose f117ead0)

use ely_nsh_base::{BadgeVariant, StackVariant, TextVariant, UserCardVariant, badge, stack, text, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriverInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriverInfoProps {
    /// The driver's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// A line about them.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Rating, trips and years, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The languages they speak.
    #[prop(default)]
    pub languages: Prop<SharedString>,
    /// A card or a hover card.
    #[prop(default)]
    pub variant: Prop<DriverInfoVariant>,
}

/// The looks of [`DriverInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriverInfoVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`DriverInfo`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriverInfoEvent {
    /// Message was pressed.
    Message,
    /// Call was pressed.
    Call,
}

/// who is driving: the photo, a line about them, their rating, trips and years, and keys to message or call.
#[component]
pub fn DriverInfo(props: DriverInfoProps, cx: Scope<DriverInfoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.name).bio(props.bio).src(props.src).stats(split(copy::DI_STATS())).values(props.values).labels(split(copy::DI_WORDS())).presence(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { DriverInfoVariant::Card => UserCardVariant::Card, DriverInfoVariant::Hover => UserCardVariant::Hover }))
                        .on_message(move || cx.emit(DriverInfoEvent::Message)).on_call(move || cx.emit(DriverInfoEvent::Call))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::DI_TOP()).variant(BadgeVariant::Outline)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::DI_SPEAKS().replace("{languages}", &props.languages.get())))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
