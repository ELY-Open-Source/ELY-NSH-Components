//! 0531 MerchantLogoRow: the merchants paid most, each mark over its name in a row that wraps; one opens its spending. (compose 4b766c6f)

use ely_nsh_base::{AvatarVariant, ButtonVariant, HeadingVariant, Size, StackVariant, avatar, button, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MerchantLogoRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MerchantLogoRowProps {
    /// The merchants.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Square or round marks.
    #[prop(default)]
    pub variant: Prop<MerchantLogoRowVariant>,
    /// The marks' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`MerchantLogoRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MerchantLogoRowVariant {
    /// Square marks.
    #[default]
    Square,
    /// Round marks.
    Round,
}

/// What a [`MerchantLogoRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MerchantLogoRowEvent {
    /// A merchant was opened.
    #[args(index)]
    Select(u32),
}

/// the merchants paid most, each mark over its name in a row that wraps; one opens its spending.
#[component]
pub fn MerchantLogoRow(props: MerchantLogoRowProps, cx: Scope<MerchantLogoRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(|(i, name)| stack().variant(StackVariant::Center)
                .child(avatar().name(name.clone()).size(props.size).variant(match props.variant.get() { MerchantLogoRowVariant::Square => AvatarVariant::Square, MerchantLogoRowVariant::Round => AvatarVariant::Round }))
                .child(button().label(name).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(MerchantLogoRowEvent::Select(i as u32))))
            )).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::ML_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    marks
                )
        })
    })
}
