//! 1470 ShareLinkDialog: sharing a review link: where to send it and who may do what, a switch to allow downloads, and a password. (compose dd463052)

use ely_nsh_base::{PasswordFieldVariant, ShareSheetVariant, Size, StackVariant, password_field, share_sheet, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShareLinkDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShareLinkDialogProps {
    /// The review link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Downloads are allowed.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The sheet is shown; the inline look ignores it.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Inline or sheet.
    #[prop(default)]
    pub variant: Prop<ShareLinkDialogVariant>,
}

/// The looks of [`ShareLinkDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShareLinkDialogVariant {
    /// Inline.
    #[default]
    Inline,
    /// A sheet.
    Sheet,
}

/// What a [`ShareLinkDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShareLinkDialogEvent {
    /// A target was chosen.
    #[args(target)]
    Share(u32),
    /// The sheet asked to close.
    Close,
    /// The access changed.
    #[args(level)]
    Access(u32),
    /// Downloads were switched.
    #[args(on)]
    Downloads(bool),
    /// A password was set.
    #[args(password)]
    Password(String),
}

/// sharing a review link: where to send it and who may do what, a switch to allow downloads, and a password.
#[component]
pub fn ShareLinkDialog(props: ShareLinkDialogProps, cx: Scope<ShareLinkDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    share_sheet().title(copy::SK_TITLE()).open(props.open).targets(split(copy::SK_TARGETS())).link(props.link).labels(split(copy::SK_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ShareLinkDialogVariant::Inline => ShareSheetVariant::Inline, ShareLinkDialogVariant::Sheet => ShareSheetVariant::Sheet }))
                        .on_share(move |i: &u32| cx.emit(ShareLinkDialogEvent::Share(*i)))
                        .on_access(move |i: &u32| cx.emit(ShareLinkDialogEvent::Access(*i)))
                        .on_close(move || cx.emit(ShareLinkDialogEvent::Close))
                )
                .child(
                    switch().label(copy::SK_DOWNLOADS()).hint(copy::SK_DOWNLOADS_HINT()).on(copy::SK_ON()).off(copy::SK_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(ShareLinkDialogEvent::Downloads(*v)))
                )
                .child(
                    password_field().label(copy::SK_PASSWORD()).hint(copy::SK_PASSWORD_HINT()).reveal(copy::SK_REVEAL()).variant(PasswordFieldVariant::New).size(Size::Small).on_submit(move |p: &String| cx.emit(ShareLinkDialogEvent::Password(p.clone())))
                )
        })
    })
}
