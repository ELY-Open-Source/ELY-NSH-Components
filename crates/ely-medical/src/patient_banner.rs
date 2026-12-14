//! 0855 PatientBanner: the strip that names the patient on every clinical screen: photo, name, age, sex, birth date and record number, each allergy as a lamp-red tag, and flags like code status. (compose 3d84b62d)

use ely_nsh_base::{AvatarVariant, BadgeVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, avatar, badge, heading, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PatientBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PatientBannerProps {
    /// The patient's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Age and sex, birth date, record number.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Their allergies.
    #[prop(default)]
    pub allergies: Prop<Vec<SharedString>>,
    /// Code status, isolation and the like.
    #[prop(default)]
    pub flags: Prop<Vec<SharedString>>,
    /// Strip or ink.
    #[prop(default)]
    pub variant: Prop<PatientBannerVariant>,
}

/// The looks of [`PatientBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PatientBannerVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// the strip that names the patient on every clinical screen: photo, name, age, sex, birth date and record number, each allergy as a lamp-red tag, and flags like code status.
#[component]
pub fn PatientBanner(props: PatientBannerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tags = dynamic(move || {
                let allergies = props.allergies.get();
                let none = if allergies.is_empty() { vec![SharedString::from(copy::PB_NKDA())] } else { Vec::new() };
                stack().variant(StackVariant::Row)
                    .children(none.into_iter().map(|n| badge().label(n).variant(BadgeVariant::Outline).size(Size::Small)))
                    .children(allergies.into_iter().map(|a| badge().label(a).variant(BadgeVariant::Accent).size(Size::Small)))
                    .children(props.flags.get().into_iter().map(|f| badge().label(f).variant(BadgeVariant::Ink).size(Size::Small)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Square)
                        )
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                        )
                )
                .child(
                    kpi_strip().label(copy::PB_LABEL()).items(split(copy::PB_FACTS())).values(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { PatientBannerVariant::Strip => KpiStripVariant::Strip, PatientBannerVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    tags
                )
        })
    })
}
