//! 2600 HallucinationFlag: flagging a made-up claim: the answer with the claim marked, what the sources say, the kinds of error to tick, and a key to flag it. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CalloutVariant, HighlightVariant, Size, StackVariant, button, callout, checkbox_group, highlight, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HallucinationFlag`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HallucinationFlagProps {
    /// The answer.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The claim to mark.
    #[prop(default)]
    pub claim: Prop<SharedString>,
    /// What the sources say.
    #[prop(default)]
    pub evidence: Prop<SharedString>,
    /// A fill or an underline.
    #[prop(default)]
    pub variant: Prop<HallucinationFlagVariant>,
}

/// The looks of [`HallucinationFlag`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HallucinationFlagVariant {
    /// A fill.
    #[default]
    Fill,
    /// An underline.
    Underline,
}

/// What a [`HallucinationFlag`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HallucinationFlagEvent {
    /// The claim was flagged.
    #[args(kinds)]
    Flag(Vec<String>),
}

/// flagging a made-up claim: the answer with the claim marked, what the sources say, the kinds of error to tick, and a key to flag it.
#[component]
pub fn HallucinationFlag(props: HallucinationFlagProps, cx: Scope<HallucinationFlagEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kinds = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    highlight().text(props.text).query(props.claim)
                        .variant(Prop::bind(move || match props.variant.get() { HallucinationFlagVariant::Fill => HighlightVariant::Fill, HallucinationFlagVariant::Underline => HighlightVariant::Underline }))
                )
                .child(
                    callout().title(copy::HF_SOURCES()).body(props.evidence).variant(CalloutVariant::Note)
                )
                .child(
                    checkbox_group().label(copy::HF_KINDS()).items(split(copy::HF_KIND_NAMES())).size(Size::Small)
                        .value(Prop::bind(move || kinds.with(|k| k.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>()))).on_change(move |v: &Vec<String>| kinds.set(v.clone()))
                )
                .child(
                    button().label(copy::HF_FLAG()).variant(ButtonVariant::Accent).disabled(Prop::bind(move || kinds.with(|k| k.is_empty()))).on_press(move || cx.emit(HallucinationFlagEvent::Flag(kinds.get_untracked())))
                )
        })
    })
}
