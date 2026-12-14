//! 0557 RepaymentSchedule: every payment of a loan as an outline: each year's totals, opened to its months with principal, interest and the balance left. (compose 4b766c6f)

use ely_nsh_base::{PanelVariant, TreeTableVariant, number_display, panel, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RepaymentSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RepaymentScheduleProps {
    /// The amount borrowed.
    #[prop(default)]
    pub principal: Prop<f64>,
    /// The yearly rate, in percent.
    #[prop(default)]
    pub rate: Prop<f64>,
    /// The term, in months.
    #[prop(default)]
    pub months: Prop<u32>,
    /// Ruled or outlined table.
    #[prop(default)]
    pub variant: Prop<RepaymentScheduleVariant>,
}

/// The looks of [`RepaymentSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RepaymentScheduleVariant {
    /// A ruled table.
    #[default]
    Table,
    /// An outlined table.
    Outline,
}

/// every payment of a loan as an outline: each year's totals, opened to its months with principal, interest and the balance left.
#[component]
pub fn RepaymentSchedule(props: RepaymentScheduleProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let plan = move || {
                let (p, n, r) = (props.principal.get(), props.months.get().max(1), props.rate.get() / 1200.0);
                let pay = if r > 0.0 { p * r / (1.0 - (1.0 + r).powf(-(n as f64))) } else { p / n as f64 };
                let (mut balance, mut rows, mut depths) = (p, Vec::new(), Vec::new());
                for year in 0..n.div_ceil(12) {
                    let mut months = Vec::new();
                    let (mut principal, mut interest) = (0.0, 0.0);
                    for m in year * 12..((year + 1) * 12).min(n) {
                        let i = balance * r;
                        balance = (balance - (pay - i)).max(0.0);
                        principal += pay - i;
                        interest += i;
                        months.push(vec![SharedString::from(copy::RE_MONTH().replace("{n}", &(m + 1).to_string())), format!("{:.2}", pay - i).into(), format!("{i:.2}").into(), format!("{balance:.2}").into()]);
                    }
                    rows.push(vec![SharedString::from(copy::RE_YEAR().replace("{n}", &(year + 1).to_string())), format!("{principal:.2}").into(), format!("{interest:.2}").into(), format!("{balance:.2}").into()]);
                    depths.push(0);
                    depths.extend(months.iter().map(|_| 1));
                    rows.extend(months);
                }
                (rows, depths, pay)
            };
            panel().title(copy::RE_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    number_display().label(copy::RE_PAYMENT()).value(Prop::bind(move || plan().2)).decimals(2)
                )
                .child(
                    tree_table().label(copy::RE_TABLE()).columns(split(copy::RE_COLUMNS())).rows(Prop::bind(move || plan().0)).depths(Prop::bind(move || plan().1))
                        .variant(Prop::bind(move || match props.variant.get() { RepaymentScheduleVariant::Table => TreeTableVariant::Table, RepaymentScheduleVariant::Outline => TreeTableVariant::Outline }))
                )
        })
    })
}
