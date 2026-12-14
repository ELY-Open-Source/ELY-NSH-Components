//! 1474 DeliverySpec: what the master must be: the outlet, the container, codec, picture, sound and loudness, and a note on what gets turned back. (compose dd463052)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, HeadingVariant, StackVariant, callout, description_list, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliverySpec`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliverySpecProps {
    /// Who it is delivered to.
    #[prop(default)]
    pub outlet: Prop<SharedString>,
    /// The container, codec, picture, frame rate, sound and loudness, as shown.
    #[prop(default)]
    pub specs: Prop<Vec<SharedString>>,
    /// What gets turned back.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<DeliverySpecVariant>,
}

/// The looks of [`DeliverySpec`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliverySpecVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// what the master must be: the outlet, the container, codec, picture, sound and loudness, and a note on what gets turned back.
#[component]
pub fn DeliverySpec(props: DeliverySpecProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.outlet).index(copy::DS_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    description_list().title(copy::DS_TITLE()).terms(split(copy::DS_TERMS())).details(props.specs)
                        .variant(Prop::bind(move || match props.variant.get() { DeliverySpecVariant::Rows => DescriptionListVariant::Rows, DeliverySpecVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    callout().title(copy::DS_NOTE()).body(props.note).variant(CalloutVariant::Warning)
                )
        })
    })
}
