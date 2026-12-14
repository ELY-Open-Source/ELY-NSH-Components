//! 1553 PrivacyMask: a camera's privacy mask: the picture with and without the mask side by side under a divider, and a switch to turn the mask on. (compose 7fde77d6)

use ely_nsh_base::{ImageCompareVariant, Size, StackVariant, image_compare, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PrivacyMask`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PrivacyMaskProps {
    /// The picture without the mask.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The picture with the mask.
    #[prop(default)]
    pub after: Prop<SharedString>,
    /// The mask is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A wipe or fade.
    #[prop(default)]
    pub variant: Prop<PrivacyMaskVariant>,
}

/// The looks of [`PrivacyMask`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PrivacyMaskVariant {
    /// A wipe.
    #[default]
    Wipe,
    /// A fade.
    Fade,
}

/// What a [`PrivacyMask`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PrivacyMaskEvent {
    /// The mask was switched.
    #[args(on)]
    Change(bool),
}

/// a camera's privacy mask: the picture with and without the mask side by side under a divider, and a switch to turn the mask on.
#[component]
pub fn PrivacyMask(props: PrivacyMaskProps, cx: Scope<PrivacyMaskEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image_compare().before(props.before).after(props.after).labels(split(copy::PM_WORDS())).value(0.5).ratio(1.333)
                        .variant(Prop::bind(move || match props.variant.get() { PrivacyMaskVariant::Wipe => ImageCompareVariant::Wipe, PrivacyMaskVariant::Fade => ImageCompareVariant::Fade }))
                )
                .child(
                    switch().label(copy::PM_LABEL()).hint(copy::PM_HINT()).on(copy::PM_ON()).off(copy::PM_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(PrivacyMaskEvent::Change(*v)))
                )
        })
    })
}
