//! 0671 ReferralInvite: inviting friends: what both sides get, the invite code in a window with a copy key, the friends who joined counted, and a share sheet for the link. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, CounterVariant, MonoReadoutVariant, PanelVariant, ShareSheetVariant, Size, StackVariant, TextVariant, button, copy_button, counter, mono_readout, panel, share_sheet, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReferralInvite`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReferralInviteProps {
    /// The invite code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The invite link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Friends who joined.
    #[prop(default)]
    pub joined: Prop<u32>,
    /// A sheet or inline share.
    #[prop(default)]
    pub variant: Prop<ReferralInviteVariant>,
}

/// The looks of [`ReferralInvite`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReferralInviteVariant {
    /// A share sheet.
    #[default]
    Sheet,
    /// An inline share.
    Inline,
}

/// What a [`ReferralInvite`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReferralInviteEvent {
    /// The link was shared to a target.
    #[args(target)]
    Share(u32),
}

/// inviting friends: what both sides get, the invite code in a window with a copy key, the friends who joined counted, and a share sheet for the link.
#[component]
pub fn ReferralInvite(props: ReferralInviteProps, cx: Scope<ReferralInviteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::RI_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    text().text(copy::RI_OFFER()).variant(TextVariant::Body)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::RI_CODE()).value(props.code).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            copy_button().value(props.code).label(copy::RI_COPY()).variant(CopyButtonVariant::Outline)
                        )
                )
                .child(
                    counter().label(copy::RI_JOINED()).value(props.joined).places(3).variant(CounterVariant::Cells).size(Size::Small)
                )
                .child(
                    button().label(copy::RI_SHARE()).variant(ButtonVariant::Primary).on_press(move || open.set(true))
                )
                .child(
                    share_sheet().title(copy::RI_SHARE()).open(Prop::bind(move || open.get())).targets(split(copy::RI_TARGETS())).link(props.link).labels(split(copy::RI_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ReferralInviteVariant::Sheet => ShareSheetVariant::Sheet, ReferralInviteVariant::Inline => ShareSheetVariant::Inline }))
                        .on_share(move |i: &u32| cx.emit(ReferralInviteEvent::Share(*i))).on_close(move || open.set(false))
                )
        })
    })
}
