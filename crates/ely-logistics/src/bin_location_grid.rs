//! 0723 BinLocationGrid: the bins of one aisle as a grid of keys, the aisle chosen on a strip; a bin pressed latches and shows what it holds. (compose ad5a89da)

use ely_nsh_base::{Size, StackVariant, TextVariant, ToggleButtonVariant, segmented_nav, stack, text, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BinLocationGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BinLocationGridProps {
    /// The aisles.
    #[prop(default)]
    pub aisles: Prop<Vec<SharedString>>,
    /// Each aisle's bin codes.
    #[prop(default)]
    pub bins: Prop<Vec<Vec<SharedString>>>,
    /// What each bin holds, aisle by aisle; empty for none.
    #[prop(default)]
    pub contents: Prop<Vec<Vec<SharedString>>>,
    /// Ink or accent keys.
    #[prop(default)]
    pub variant: Prop<BinLocationGridVariant>,
}

/// The looks of [`BinLocationGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BinLocationGridVariant {
    /// Ink keys.
    #[default]
    Ink,
    /// Accent keys.
    Accent,
}

/// What a [`BinLocationGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BinLocationGridEvent {
    /// A bin was picked.
    #[args(aisle, bin)]
    Pick(u32, u32),
}

/// the bins of one aisle as a grid of keys, the aisle chosen on a strip; a bin pressed latches and shows what it holds.
#[component]
pub fn BinLocationGrid(props: BinLocationGridProps, cx: Scope<BinLocationGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let aisle = signal(0u32);
            let bin = signal(None::<u32>);
            let grid = dynamic(move || {
                let a = aisle.get();
                let codes = props.bins.with(|b| b.get(a as usize).cloned().unwrap_or_default());
                stack().variant(StackVariant::Grid).columns(4).children(codes.into_iter().enumerate().map(|(i, code)|
                    toggle_button().label(code).pressed(bin.get() == Some(i as u32)).size(Size::Small)
                        .variant(match props.variant.get() { BinLocationGridVariant::Ink => ToggleButtonVariant::Ink, BinLocationGridVariant::Accent => ToggleButtonVariant::Accent })
                        .on_change(move |_: &bool| { bin.set(Some(i as u32)); cx.emit(BinLocationGridEvent::Pick(a, i as u32)) })
                )).into_element()
            });
            let held = dynamic(move || match bin.get() {
                Some(i) => {
                    let what = props.contents.with(|c| c.get(aisle.get() as usize).and_then(|r| r.get(i as usize)).cloned().unwrap_or_default());
                    text().text(if what.is_empty() { SharedString::from(copy::BG_EMPTY()) } else { what }).variant(TextVariant::Card).into_element()
                }
                None => text().text(copy::BG_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::BG_AISLES()).items(props.aisles).current(Prop::bind(move || aisle.get())).on_change(move |i: &u32| { aisle.set(*i); bin.set(None) })
                )
                .child(
                    grid
                )
                .child(
                    held
                )
        })
    })
}
