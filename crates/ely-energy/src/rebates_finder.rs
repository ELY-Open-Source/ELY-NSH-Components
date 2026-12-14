//! 2386 RebatesFinder: rebates and incentives: kinds to filter by, and each rebate with its amount as a tile to open. (compose df1b3680)

use ely_nsh_base::{CardGridVariant, ChipSelectVariant, StackVariant, card_grid, chip_select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RebatesFinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RebatesFinderProps {
    /// Each rebate.
    #[prop(default)]
    pub rebates: Prop<Vec<SharedString>>,
    /// Each rebate's amount.
    #[prop(default)]
    pub amounts: Prop<Vec<SharedString>>,
    /// Each rebate's kind, by place in the filters.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<RebatesFinderVariant>,
}

/// The looks of [`RebatesFinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RebatesFinderVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`RebatesFinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RebatesFinderEvent {
    /// A rebate was opened.
    #[args(rebate)]
    Open(u32),
}

/// rebates and incentives: kinds to filter by, and each rebate with its amount as a tile to open.
#[component]
pub fn RebatesFinder(props: RebatesFinderProps, cx: Scope<RebatesFinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(Vec::<SharedString>::new());
            let shown = move || { let all = split(copy::RF_KINDS()); props.kinds.with(|k| k.iter().enumerate().filter(|(_, x)| picked.with(|p| p.is_empty() || all.get(**x as usize).is_some_and(|n| p.contains(n)))).map(|(i, _)| i).collect::<Vec<_>>()) };
            let pick = move |v: Prop<Vec<SharedString>>| move || shown().into_iter().map(|i| v.with(|x| x.get(i).cloned().unwrap_or_default())).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::RF_FILTER()).items(split(copy::RF_KINDS())).value(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RebatesFinderVariant::Outline => ChipSelectVariant::Outline, RebatesFinderVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    card_grid().label(copy::RF_TITLE()).titles(Prop::bind(pick(props.rebates))).meta(Prop::bind(pick(props.amounts))).variant(CardGridVariant::Grid)
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(RebatesFinderEvent::Open(*n as u32)) })
                )
        })
    })
}
