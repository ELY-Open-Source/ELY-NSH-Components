//! 2422 CertificateWallet: the certificate wallet: a field to find one, and the certificates as cards with issuer and expiry, to open. (compose 13cd6e1b)

use ely_nsh_base::{CardGridVariant, Size, StackVariant, TextVariant, card_grid, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CertificateWallet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CertificateWalletProps {
    /// The certificates.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Who issued each.
    #[prop(default)]
    pub issuers: Prop<Vec<SharedString>>,
    /// When each expires.
    #[prop(default)]
    pub expires: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<CertificateWalletVariant>,
}

/// The looks of [`CertificateWallet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CertificateWalletVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`CertificateWallet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CertificateWalletEvent {
    /// A certificate was opened.
    #[args(certificate)]
    Open(u32),
}

/// the certificate wallet: a field to find one, and the certificates as cards with issuer and expiry, to open.
#[component]
pub fn CertificateWallet(props: CertificateWalletProps, cx: Scope<CertificateWalletEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let shown = move || { let q = query.get().to_lowercase(); props.titles.with(|t| t.iter().enumerate().filter(|(_, n)| n.to_lowercase().contains(&q)).map(|(i, _)| i).collect::<Vec<_>>()) };
            let cell = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let meta = move || shown().into_iter().map(|i| SharedString::from(copy::CW_META().replace("{issuer}", &props.issuers.with(|v| cell(v, i))).replace("{date}", &props.expires.with(|v| cell(v, i))))).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CW_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::CW_FIND_HINT()).clear(copy::CW_CLEAR()).size(Size::Small)
                        .on_change(move |v: &String| query.set(SharedString::from(v.clone())))
                )
                .child(
                    card_grid().label(copy::CW_TITLE()).titles(Prop::bind(move || shown().into_iter().map(|i| props.titles.with(|t| cell(t, i))).collect::<Vec<_>>())).meta(Prop::bind(meta))
                        .variant(Prop::bind(move || match props.variant.get() { CertificateWalletVariant::Grid => CardGridVariant::Grid, CertificateWalletVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(CertificateWalletEvent::Open(*n as u32)) })
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(if shown().is_empty() { copy::CW_NONE() } else { SharedString::default() }))).variant(TextVariant::Muted)
                )
        })
    })
}
