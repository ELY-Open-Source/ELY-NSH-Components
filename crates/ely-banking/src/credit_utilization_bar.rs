//! 0527 CreditUtilizationBar: how much of the credit limit is in use as a scanned bar, a lamp past the advised line, used, limit and left in a strip. (compose 4b766c6f)

use ely_nsh_base::{LedIndicatorVariant, ProgressBarVariant, StackVariant, kpi_strip, led_indicator, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CreditUtilizationBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CreditUtilizationBarProps {
    /// The balance owed.
    #[prop(default)]
    pub used: Prop<f64>,
    /// The credit limit.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// The advised most, in percent.
    #[prop(default)]
    pub advised: Prop<f64>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Scanned or celled bar.
    #[prop(default)]
    pub variant: Prop<CreditUtilizationBarVariant>,
}

/// The looks of [`CreditUtilizationBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CreditUtilizationBarVariant {
    /// A scanned bar.
    #[default]
    Scan,
    /// A celled bar.
    Cells,
}

/// how much of the credit limit is in use as a scanned bar, a lamp past the advised line, used, limit and left in a strip.
#[component]
pub fn CreditUtilizationBar(props: CreditUtilizationBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || if props.limit.get() > 0.0 { (props.used.get() / props.limit.get() * 100.0).min(100.0) } else { 0.0 };
            let money = move |v: f64| SharedString::from(format!("{v:.2} {}", props.currency.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_bar().label(copy::CU_TITLE()).format(copy::CU_SHARE()).value(Prop::bind(share))
                                .variant(Prop::bind(move || match props.variant.get() { CreditUtilizationBarVariant::Scan => ProgressBarVariant::Scan, CreditUtilizationBarVariant::Cells => ProgressBarVariant::Cells }))
                        )
                        .child(
                            led_indicator().label(copy::CU_HIGH()).lit(Prop::bind(move || share() > props.advised.get())).on(copy::CU_HIGH_ON()).off(copy::CU_HIGH_OFF()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    kpi_strip().label(copy::CU_FIGURES()).items(split(copy::CU_FIGURE_NAMES()))
                        .values(Prop::bind(move || vec![money(props.used.get()), money(props.limit.get()), money((props.limit.get() - props.used.get()).max(0.0))]))
                )
        })
    })
}
