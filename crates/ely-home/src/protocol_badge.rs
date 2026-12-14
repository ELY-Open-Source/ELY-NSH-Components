//! 1606 ProtocolBadge: the protocol a device speaks as a tag, with its radio band beside it. (compose 7fde77d6)

use ely_nsh_base::{BadgeVariant, CodeVariant, Size, StackVariant, badge, code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProtocolBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProtocolBadgeProps {
    /// The protocol: 0 Zigbee, 1 Z-Wave, 2 Thread, 3 Matter, 4 Wi-Fi, 5 Bluetooth.
    #[prop(default)]
    pub protocol: Prop<u32>,
    /// An ink or outline tag.
    #[prop(default)]
    pub variant: Prop<ProtocolBadgeVariant>,
}

/// The looks of [`ProtocolBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProtocolBadgeVariant {
    /// An ink tag.
    #[default]
    Ink,
    /// An outline tag.
    Outline,
}

/// the protocol a device speaks as a tag, with its radio band beside it.
#[component]
pub fn ProtocolBadge(props: ProtocolBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            stack().variant(StackVariant::Row)
                .child(
                    badge().label(Prop::bind(move || pick(copy::PR_NAMES(), props.protocol.get()))).announce(Prop::bind(move || pick(copy::PR_NAMES(), props.protocol.get()))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ProtocolBadgeVariant::Ink => BadgeVariant::Ink, ProtocolBadgeVariant::Outline => BadgeVariant::Outline }))
                )
                .child(
                    code().text(Prop::bind(move || pick(copy::PR_BANDS(), props.protocol.get()))).variant(CodeVariant::Muted)
                )
        })
    })
}
