//! 0789 CustomerContactBar: reaching the recipient from the road: their face and name, when they were last reached, and keys to call, text or ask the depot to. (compose ad5a89da)

use ely_nsh_base::{AvatarVariant, ButtonGroupVariant, RelativeTimeVariant, Size, StackVariant, TextVariant, avatar, button_group, relative_time, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerContactBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerContactBarProps {
    /// The recipient.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// When they were last reached, in milliseconds since the Unix epoch; 0 for never.
    #[prop(default)]
    pub last: Prop<f64>,
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<CustomerContactBarVariant>,
}

/// The looks of [`CustomerContactBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerContactBarVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Primary,
}

/// What a [`CustomerContactBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomerContactBarEvent {
    /// Call, text or the depot was picked.
    #[args(channel)]
    Contact(u32),
}

/// reaching the recipient from the road: their face and name, when they were last reached, and keys to call, text or ask the depot to.
#[component]
pub fn CustomerContactBar(props: CustomerContactBarProps, cx: Scope<CustomerContactBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let when = dynamic(move || if props.last.get() == 0.0 { text().text(copy::CB_NEVER()).variant(TextVariant::Muted).into_element() } else {
                relative_time().time(props.last.get()).label(copy::CB_LAST()).units(split(copy::CB_UNITS())).variant(RelativeTimeVariant::Inline).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.name).src(props.photo).variant(AvatarVariant::Round)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().text(props.name).variant(TextVariant::Body)
                        )
                        .child(
                            when
                        )
                )
                .child(
                    button_group().label(copy::CB_ACTIONS()).items(split(copy::CB_CHANNELS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CustomerContactBarVariant::Outline => ButtonGroupVariant::Outline, CustomerContactBarVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(CustomerContactBarEvent::Contact(*i)))
                )
        })
    })
}
