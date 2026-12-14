//! 1835 VisaRequirement: whether a visa is needed: the answer on a banner coloured by it, how long one may stay, the cost and the wait, and a link to the official source. (compose f117ead0)

use ely_nsh_base::{AlertVariant, DescriptionListVariant, LinkVariant, StackVariant, alert, description_list, link, stack};
use nsh_core::prelude::*;

use crate::copy;

const LOOKS: [AlertVariant; 3] = [AlertVariant::Success, AlertVariant::Info, AlertVariant::Warning];

/// The props of [`VisaRequirement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VisaRequirementProps {
    /// 0 not needed, 1 apply online, 2 visa needed.
    #[prop(default)]
    pub result: Prop<u32>,
    /// Stay allowed, cost and processing time, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<VisaRequirementVariant>,
}

/// The looks of [`VisaRequirement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VisaRequirementVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`VisaRequirement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VisaRequirementEvent {
    /// The source link was pressed.
    Source,
}

/// whether a visa is needed: the answer on a banner coloured by it, how long one may stay, the cost and the wait, and a link to the official source.
#[component]
pub fn VisaRequirement(props: VisaRequirementProps, cx: Scope<VisaRequirementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::VI_RESULTS()).into_iter().nth(props.result.get().min(2) as usize).unwrap_or_default()))).body(copy::VI_BODY()).variant(Prop::bind(move || LOOKS[props.result.get().min(2) as usize]))
                )
                .child(
                    description_list().title(copy::VI_TITLE()).terms(split(copy::VI_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { VisaRequirementVariant::Rows => DescriptionListVariant::Rows, VisaRequirementVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    link().text(copy::VI_SOURCE()).variant(LinkVariant::External).on_press(move || cx.emit(VisaRequirementEvent::Source))
                )
        })
    })
}
