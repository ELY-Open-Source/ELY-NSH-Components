//! 1913 InviteLink: a group's invite link: the link with its copy key, how long it lasts, how many times it may be used, and a reset that asks first. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, CodeVariant, CopyButtonVariant, FrameVariant, InlineConfirmVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, Size, StackVariant, caption, code, copy_button, frame, inline_confirm, number_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InviteLink`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InviteLinkProps {
    /// The invite link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// How many times it has been used.
    #[prop(default)]
    pub uses: Prop<u32>,
    /// A framed or ruled link.
    #[prop(default)]
    pub variant: Prop<InviteLinkVariant>,
}

/// The looks of [`InviteLink`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InviteLinkVariant {
    /// A bracketed link.
    #[default]
    Bracket,
    /// A ruled link.
    Ruler,
}

/// What a [`InviteLink`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InviteLinkEvent {
    /// How long it lasts changed: 0 1 day, 1 7 days, 2 never.
    #[args(span)]
    Expiry(u32),
    /// The use limit changed; 0 is none.
    #[args(uses)]
    Limit(f64),
    /// A new link was made.
    Reset,
}

/// a group's invite link: the link with its copy key, how long it lasts, how many times it may be used, and a reset that asks first.
#[component]
pub fn InviteLink(props: InviteLinkProps, cx: Scope<InviteLinkEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::IL_TAG())
                .variant(Prop::bind(move || match props.variant.get() { InviteLinkVariant::Bracket => FrameVariant::Bracket, InviteLinkVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    code().text(props.link).variant(CodeVariant::Ink)
                                )
                                .child(
                                    copy_button().value(props.link).label(copy::IL_COPY()).variant(CopyButtonVariant::Outline)
                                )
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::IL_USED().replace("{n}", &props.uses.get().to_string())))).variant(CaptionVariant::Note)
                        )
                        .child(
                            segmented_control().label(copy::IL_EXPIRES()).items(split(copy::IL_SPANS())).value(1u32).size(Size::Small).variant(SegmentedControlVariant::Outline)
                                .on_change(move |i: &u32| cx.emit(InviteLinkEvent::Expiry(*i)))
                        )
                        .child(
                            number_field().label(copy::IL_LIMIT()).hint(copy::IL_LIMIT_HINT()).value(0.0).range(NumberRange::new(0.0, 1000.0, 1.0)).units(split(copy::IL_UNITS())).variant(NumberFieldVariant::Spin).size(Size::Small)
                                .on_change(move |v: &f64| cx.emit(InviteLinkEvent::Limit(*v)))
                        )
                        .child(
                            inline_confirm().action(copy::IL_RESET()).prompt(copy::IL_RESET_ASK()).confirm(copy::IL_RESET_YES()).cancel(copy::IL_CANCEL()).done(copy::IL_RESET_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                                .on_confirm(move || cx.emit(InviteLinkEvent::Reset))
                        )
                )
        })
    })
}
