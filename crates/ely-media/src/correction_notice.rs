//! 1973 CorrectionNotice: a note that a story was changed: what was wrong, what is right, when it was fixed, and a key to see the earlier text. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, Size, StackVariant, button, callout, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CorrectionNotice`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CorrectionNoticeProps {
    /// What the story said.
    #[prop(default)]
    pub wrong: Prop<SharedString>,
    /// What it says now.
    #[prop(default)]
    pub right: Prop<SharedString>,
    /// When it was fixed.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A note or a warning.
    #[prop(default)]
    pub variant: Prop<CorrectionNoticeVariant>,
}

/// The looks of [`CorrectionNotice`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CorrectionNoticeVariant {
    /// A note.
    #[default]
    Note,
    /// A warning.
    Warning,
}

/// What a [`CorrectionNotice`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CorrectionNoticeEvent {
    /// The earlier text was asked for.
    Earlier,
}

/// a note that a story was changed: what was wrong, what is right, when it was fixed, and a key to see the earlier text.
#[component]
pub fn CorrectionNotice(props: CorrectionNoticeProps, cx: Scope<CorrectionNoticeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(Prop::bind(move || SharedString::from(copy::CN_TITLE().replace("{time}", &props.time.get())))).body(props.right)
                        .variant(Prop::bind(move || match props.variant.get() { CorrectionNoticeVariant::Note => CalloutVariant::Note, CorrectionNoticeVariant::Warning => CalloutVariant::Warning }))
                )
                .child(
                    description_list().title(copy::CN_CHANGE()).terms(split(copy::CN_TERMS())).details(Prop::bind(move || vec![props.wrong.get(), props.right.get()])).variant(DescriptionListVariant::Cells)
                )
                .child(
                    button().label(copy::CN_EARLIER()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(CorrectionNoticeEvent::Earlier))
                )
        })
    })
}
