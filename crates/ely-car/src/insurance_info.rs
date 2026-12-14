//! 1723 InsuranceInfo: the car's insurance: the insurer, policy, cover and renewal, the policy number to copy, and a key to call the claims line. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, PanelVariant, Size, StackVariant, button, code, copy_button, description_list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InsuranceInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InsuranceInfoProps {
    /// The insurer, cover and renewal date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The policy number.
    #[prop(default)]
    pub policy: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<InsuranceInfoVariant>,
}

/// The looks of [`InsuranceInfo`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InsuranceInfoVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`InsuranceInfo`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InsuranceInfoEvent {
    /// Call claims was pressed.
    Call,
}

/// the car's insurance: the insurer, policy, cover and renewal, the policy number to copy, and a key to call the claims line.
#[component]
pub fn InsuranceInfo(props: InsuranceInfoProps, cx: Scope<InsuranceInfoEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::II_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::II_POLICY_TITLE()).terms(split(copy::II_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { InsuranceInfoVariant::Rows => DescriptionListVariant::Rows, InsuranceInfoVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            code().text(props.policy)
                        )
                        .child(
                            copy_button().value(props.policy).label(copy::II_COPY()).size(Size::Small)
                        )
                )
                .child(
                    button().label(copy::II_CALL()).variant(ButtonVariant::Primary).on_press(move || cx.emit(InsuranceInfoEvent::Call))
                )
        })
    })
}
