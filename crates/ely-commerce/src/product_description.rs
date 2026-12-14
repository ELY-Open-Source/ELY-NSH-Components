//! 0598 ProductDescription: the long description clipped to a few lines that open in place, with the product's highlights as a numbered list under it. (compose bb3b4726)

use ely_nsh_base::{HeadingVariant, ListVariant, StackVariant, heading, list, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductDescription`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductDescriptionProps {
    /// The description.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The highlights.
    #[prop(default)]
    pub highlights: Prop<Vec<SharedString>>,
    /// Lines shown before it is opened.
    #[prop(default)]
    pub lines: Prop<u32>,
    /// Plain rows or an index.
    #[prop(default)]
    pub variant: Prop<ProductDescriptionVariant>,
}

/// The looks of [`ProductDescription`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductDescriptionVariant {
    /// Highlights in rows.
    #[default]
    Rows,
    /// Highlights numbered.
    Index,
}

/// What a [`ProductDescription`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductDescriptionEvent {
    /// The description was opened or closed.
    #[args(open)]
    Toggle(bool),
}

/// the long description clipped to a few lines that open in place, with the product's highlights as a numbered list under it.
#[component]
pub fn ProductDescription(props: ProductDescriptionProps, cx: Scope<ProductDescriptionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PD_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    truncate().text(props.text).lines(props.lines).more(copy::PD_MORE()).less(copy::PD_LESS()).on_toggle(move |o: &bool| cx.emit(ProductDescriptionEvent::Toggle(*o)))
                )
                .child(
                    list().label(copy::PD_HIGHLIGHTS()).items(props.highlights).empty(copy::PD_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { ProductDescriptionVariant::Rows => ListVariant::Rows, ProductDescriptionVariant::Index => ListVariant::Index }))
                )
        })
    })
}
