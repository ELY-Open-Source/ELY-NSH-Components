//! 1565 AirQualityCard: the air indoors on a card: the index above its band, and the particle, VOC and CO2 readings. (compose 7fde77d6)

use ely_nsh_base::{CardVariant, KpiStripVariant, card, kpi_strip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AirQualityCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AirQualityCardProps {
    /// The air quality index, as shown.
    #[prop(default)]
    pub index: Prop<SharedString>,
    /// The band the index falls in.
    #[prop(default)]
    pub band: Prop<SharedString>,
    /// PM2.5, PM10, VOC and CO2, as shown.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// An outline or ink card.
    #[prop(default)]
    pub variant: Prop<AirQualityCardVariant>,
}

/// The looks of [`AirQualityCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AirQualityCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// the air indoors on a card: the index above its band, and the particle, VOC and CO2 readings.
#[component]
pub fn AirQualityCard(props: AirQualityCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(copy::AQ_TITLE()).meta(props.index).body(props.band)
                .variant(Prop::bind(move || match props.variant.get() { AirQualityCardVariant::Outline => CardVariant::Outline, AirQualityCardVariant::Ink => CardVariant::Ink }))
                .child(
                    kpi_strip().label(copy::AQ_READINGS()).items(split(copy::AQ_ITEMS())).values(props.values).variant(KpiStripVariant::Strip)
                )
        })
    })
}
