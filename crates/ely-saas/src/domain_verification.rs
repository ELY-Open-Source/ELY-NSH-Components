//! 1094 DomainVerification: proving a company owns its email domain: the domain, the TXT record to add at its DNS host with a copy key, the check's state, and a key to check now. (compose ffc44666)

use ely_nsh_base::{BadgeVariant, CodeBlockVariant, DescriptionListVariant, HeadingVariant, LoadingButtonVariant, Size, StackVariant, TextVariant, badge, code_block, description_list, heading, loading_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DomainVerification`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DomainVerificationProps {
    /// The domain.
    #[prop(default)]
    pub domain: Prop<SharedString>,
    /// The TXT value to add.
    #[prop(default)]
    pub record: Prop<SharedString>,
    /// 0 not checked, 1 checking, 2 verified, 3 not found.
    #[prop(default)]
    pub state: Prop<u32>,
    /// A panel or bare record.
    #[prop(default)]
    pub variant: Prop<DomainVerificationVariant>,
}

/// The looks of [`DomainVerification`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DomainVerificationVariant {
    /// A panel.
    #[default]
    Panel,
    /// A bare record.
    Bare,
}

/// What a [`DomainVerification`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DomainVerificationEvent {
    /// A check was asked for.
    Check,
}

/// proving a company owns its email domain: the domain, the TXT record to add at its DNS host with a copy key, the check's state, and a key to check now.
#[component]
pub fn DomainVerification(props: DomainVerificationProps, cx: Scope<DomainVerificationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.domain).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::DV_STATES()).into_iter().nth(props.state.get() as usize).unwrap_or_default())))
                                .variant(Prop::bind(move || match props.state.get() { 2 => BadgeVariant::Accent, 3 => BadgeVariant::Live, _ => BadgeVariant::Outline })).size(Size::Small)
                        )
                )
                .child(
                    description_list().title(copy::DV_RECORD()).terms(split(copy::DV_TERMS())).details(Prop::bind(move || vec![SharedString::from("TXT"), SharedString::from("@"), props.record.get()])).variant(DescriptionListVariant::Cells)
                )
                .child(
                    code_block().code(props.record).title(copy::DV_VALUE()).copy(copy::DV_COPY())
                        .variant(Prop::bind(move || match props.variant.get() { DomainVerificationVariant::Panel => CodeBlockVariant::Panel, DomainVerificationVariant::Bare => CodeBlockVariant::Bare }))
                )
                .child(
                    text().text(copy::DV_WAIT()).variant(TextVariant::Muted)
                )
                .child(
                    loading_button().label(copy::DV_CHECK()).loading(Prop::bind(move || props.state.get() == 1)).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(DomainVerificationEvent::Check))
                )
        })
    })
}
