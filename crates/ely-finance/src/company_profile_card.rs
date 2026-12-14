//! 0418 CompanyProfileCard: a company at a glance: what it does, folded to three lines, its sector, size and headquarters listed and its site linked. (compose b5d59089)

use ely_nsh_base::{CardVariant, DescriptionListVariant, LinkVariant, card, description_list, link, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompanyProfileCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompanyProfileCardProps {
    /// The company.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its ticker.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// What it does.
    #[prop(default)]
    pub about: Prop<SharedString>,
    /// Sector, industry, employees, headquarters and founded.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Its website.
    #[prop(default)]
    pub site: Prop<SharedString>,
    /// Outline or rail card.
    #[prop(default)]
    pub variant: Prop<CompanyProfileCardVariant>,
}

/// The looks of [`CompanyProfileCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompanyProfileCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a side rail.
    Rail,
}

/// a company at a glance: what it does, folded to three lines, its sector, size and headquarters listed and its site linked.
#[component]
pub fn CompanyProfileCard(props: CompanyProfileCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.name).meta(props.symbol)
                .variant(Prop::bind(move || match props.variant.get() { CompanyProfileCardVariant::Outline => CardVariant::Outline, CompanyProfileCardVariant::Rail => CardVariant::Rail }))
                .child(
                    truncate().text(props.about).lines(3u32).more(copy::CP_MORE()).less(copy::CP_LESS())
                )
                .child(
                    description_list().title(copy::CP_FACTS()).terms(ely_nsh_base::copy::parts(copy::CP_FACT_NAMES()).into_iter().map(SharedString::from).collect::<Vec<_>>()).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    link().text(props.site).href(props.site).variant(LinkVariant::External)
                )
        })
    })
}
