//! 1871 ShareButton: a share key that opens the share sheet: where to send it, the link with its copy key, and who may open it. (compose 514165b9)

use ely_nsh_base::{IconButtonVariant, IconGlyph, ShareSheetVariant, StackVariant, icon_button, share_sheet, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShareButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShareButtonProps {
    /// The link being shared.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Where it can be sent.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// A sheet or inline.
    #[prop(default)]
    pub variant: Prop<ShareButtonVariant>,
}

/// The looks of [`ShareButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShareButtonVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Inline.
    Inline,
}

/// What a [`ShareButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShareButtonEvent {
    /// It was sent to a target.
    #[args(target)]
    Share(u32),
}

/// a share key that opens the share sheet: where to send it, the link with its copy key, and who may open it.
#[component]
pub fn ShareButton(props: ShareButtonProps, cx: Scope<ShareButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let open = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    icon_button().glyph(IconGlyph::Upload).label(copy::SB_SHARE()).variant(IconButtonVariant::Outline).on_press(move || open.set(true))
                )
                .child(
                    share_sheet().title(copy::SB_TITLE()).open(open).targets(props.targets).link(props.link).labels(split(copy::SB_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { ShareButtonVariant::Sheet => ShareSheetVariant::Sheet, ShareButtonVariant::Inline => ShareSheetVariant::Inline }))
                        .on_share(move |i: &u32| cx.emit(ShareButtonEvent::Share(*i)))
                        .on_close(move || open.set(false))
                )
        })
    })
}
