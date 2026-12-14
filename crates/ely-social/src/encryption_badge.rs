//! 1941 EncryptionBadge: how a chat is protected: a lamp lit for end-to-end, the stamp saying which, and a link to read what it means. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, LedIndicatorVariant, LinkVariant, Size, StackVariant, badge, led_indicator, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EncryptionBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EncryptionBadgeProps {
    /// 0 end-to-end encrypted, 1 encrypted in transit only.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// An ink or outline stamp.
    #[prop(default)]
    pub variant: Prop<EncryptionBadgeVariant>,
    /// The stamp size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`EncryptionBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EncryptionBadgeVariant {
    /// An ink stamp.
    #[default]
    Ink,
    /// An outline stamp.
    Outline,
}

/// What a [`EncryptionBadge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EncryptionBadgeEvent {
    /// The read-more link was pressed.
    Learn,
}

/// how a chat is protected: a lamp lit for end-to-end, the stamp saying which, and a link to read what it means.
#[component]
pub fn EncryptionBadge(props: EncryptionBadgeProps, cx: Scope<EncryptionBadgeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    led_indicator().label(copy::EB_LABEL()).lit(Prop::bind(move || props.kind.get() == 0)).on(copy::EB_E2E_ON()).off(copy::EB_E2E_OFF()).variant(LedIndicatorVariant::Signal).size(props.size)
                )
                .child(
                    badge().size(props.size)
                        .label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::EB_KINDS()).into_iter().nth(props.kind.get().min(1) as usize).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { EncryptionBadgeVariant::Ink => BadgeVariant::Ink, EncryptionBadgeVariant::Outline => BadgeVariant::Outline }))
                )
                .child(
                    link().text(copy::EB_LEARN()).href(copy::EB_URL()).variant(LinkVariant::Inline).on_press(move || cx.emit(EncryptionBadgeEvent::Learn))
                )
        })
    })
}
