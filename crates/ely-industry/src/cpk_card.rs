//! 2243 CpkCard: process capability for one characteristic: Cpk and Ppk on segments, whether it is capable, and the limits, mean and spread behind them. (compose 247baaca)

use ely_nsh_base::{DescriptionListVariant, HeadingVariant, SegmentDisplayVariant, Size, StackVariant, TagVariant, description_list, heading, segment_display, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CpkCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CpkCardProps {
    /// The characteristic.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Cpk.
    #[prop(default)]
    pub cpk: Prop<f64>,
    /// Ppk.
    #[prop(default)]
    pub ppk: Prop<f64>,
    /// Upper limit, lower limit, mean and sigma.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<CpkCardVariant>,
}

/// The looks of [`CpkCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CpkCardVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// process capability for one characteristic: Cpk and Ppk on segments, whether it is capable, and the limits, mean and spread behind them.
#[component]
pub fn CpkCard(props: CpkCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let seg = move || match props.variant.get() { CpkCardVariant::Led => SegmentDisplayVariant::Led, CpkCardVariant::Lcd => SegmentDisplayVariant::Lcd };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            tag().label(Prop::bind(move || SharedString::from(if props.cpk.get() >= 1.33 { copy::CK_CAPABLE() } else { copy::CK_NOT() }))).size(Size::Small)
                                .variant(Prop::bind(move || if props.cpk.get() >= 1.33 { TagVariant::Outline } else { TagVariant::Ink }))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::CK_CPK()).value(Prop::bind(move || SharedString::from(format!("{:.2}", props.cpk.get())))).places(4u32).variant(Prop::bind(seg))
                        )
                        .child(
                            segment_display().label(copy::CK_PPK()).value(Prop::bind(move || SharedString::from(format!("{:.2}", props.ppk.get())))).places(4u32).variant(Prop::bind(seg))
                        )
                )
                .child(
                    description_list().title(copy::CK_BASIS()).terms(split(copy::CK_TERMS())).details(props.figures).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
