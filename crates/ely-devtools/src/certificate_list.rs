//! 1244 CertificateList: TLS certificates: a warning naming how many expire within 30 days, then each domain with its issuer, expiry and days left, and a key to renew it. (compose 82517136)

use ely_nsh_base::{AlertVariant, BadgeVariant, ButtonVariant, ListVariant, Size, StackVariant, alert, badge, button, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CertificateList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CertificateListProps {
    /// The certificates' domains.
    #[prop(default)]
    pub domains: Prop<Vec<SharedString>>,
    /// Each one's issuer.
    #[prop(default)]
    pub issuers: Prop<Vec<SharedString>>,
    /// When each expires.
    #[prop(default)]
    pub expiries: Prop<Vec<SharedString>>,
    /// Days left on each.
    #[prop(default)]
    pub days: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<CertificateListVariant>,
}

/// The looks of [`CertificateList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CertificateListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`CertificateList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CertificateListEvent {
    /// A certificate's renewal was asked for.
    #[args(certificate)]
    Renew(u32),
}

/// TLS certificates: a warning naming how many expire within 30 days, then each domain with its issuer, expiry and days left, and a key to renew it.
#[component]
pub fn CertificateList(props: CertificateListProps, cx: Scope<CertificateListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let soon = move || props.days.with(|d| d.iter().filter(|x| **x <= 30).count());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.domains.get().into_iter().enumerate().map(move |(i, d)| { let left = props.days.with(|x| x.get(i).copied().unwrap_or(0));
                stack().variant(StackVariant::Row)
                    .child(list().label(d.clone()).items(vec![d]).empty("").size(Size::Small)
                        .variant(match props.variant.get() { CertificateListVariant::Rows => ListVariant::Rows, CertificateListVariant::Index => ListVariant::Index })
                        .descriptions(vec![SharedString::from(copy::CE_LINE().replace("{issuer}", &props.issuers.with(|x| x.get(i).cloned().unwrap_or_default())).replace("{date}", &props.expiries.with(|x| x.get(i).cloned().unwrap_or_default())))]))
                    .child(badge().label(SharedString::from(copy::CE_LEFT().replace("{n}", &left.to_string()))).size(Size::Small).variant(if left <= 30 { BadgeVariant::Live } else { BadgeVariant::Outline }))
                    .child(button().label(copy::CE_RENEW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(CertificateListEvent::Renew(i as u32)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(copy::CE_SOON().replace("{n}", &soon().to_string())))).body(copy::CE_SOON_BODY()).action("").dismiss(copy::CE_DISMISS())
                        .variant(Prop::bind(move || if soon() > 0 { AlertVariant::Warning } else { AlertVariant::Success }))
                )
                .child(
                    rows
                )
        })
    })
}
