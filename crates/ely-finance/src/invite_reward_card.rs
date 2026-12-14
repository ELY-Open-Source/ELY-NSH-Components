//! 0470 InviteRewardCard: a referral: the invite code as a QR and a copy key, friends joined and rewards earned in a strip, sharing one press away. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CardVariant, QrCodeVariant, StackVariant, button, card, copy_button, kpi_strip, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InviteRewardCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InviteRewardCardProps {
    /// The invite code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The invite link the QR encodes.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Invited, joined and earned, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Ink or accent QR.
    #[prop(default)]
    pub variant: Prop<InviteRewardCardVariant>,
}

/// The looks of [`InviteRewardCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InviteRewardCardVariant {
    /// An ink QR code.
    #[default]
    Ink,
    /// An accent QR code.
    Accent,
}

/// What a [`InviteRewardCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InviteRewardCardEvent {
    /// Sharing was asked for.
    Share,
}

/// a referral: the invite code as a QR and a copy key, friends joined and rewards earned in a strip, sharing one press away.
#[component]
pub fn InviteRewardCard(props: InviteRewardCardProps, cx: Scope<InviteRewardCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::IR_TITLE()).body(copy::IR_BODY()).variant(CardVariant::Rail)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            qr_code().value(props.link).label(copy::IR_QR()).caption(props.code)
                                .variant(Prop::bind(move || match props.variant.get() { InviteRewardCardVariant::Ink => QrCodeVariant::Ink, InviteRewardCardVariant::Accent => QrCodeVariant::Accent }))
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    copy_button().value(props.code).label(copy::IR_COPY())
                                )
                                .child(
                                    button().label(copy::IR_SHARE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(InviteRewardCardEvent::Share))
                                )
                        )
                )
                .child(
                    kpi_strip().label(copy::IR_FIGURES()).items(split(copy::IR_FIGURE_NAMES())).values(props.figures)
                )
        })
    })
}
