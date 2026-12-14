//! 0375 OptionChain: calls and puts either side of the strike column for one expiry, in-the-money rows marked; a press picks a contract. (compose b5d59089)

use ely_nsh_base::{DataTableVariant, SelectItem, Size, StackVariant, data_table, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OptionChain`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OptionChainProps {
    /// Expiry dates.
    #[prop(default)]
    pub expiries: Prop<Vec<SharedString>>,
    /// Call bid, call ask, strike, put bid and put ask per strike.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The expiry shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<OptionChainVariant>,
    /// The row height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`OptionChain`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OptionChainVariant {
    /// Ruled ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`OptionChain`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OptionChainEvent {
    /// Another expiry was chosen.
    #[args(index)]
    Expiry(u32),
    /// A strike row was picked.
    #[args(index)]
    Select(u32),
}

/// calls and puts either side of the strike column for one expiry, in-the-money rows marked; a press picks a contract.
#[component]
pub fn OptionChain(props: OptionChainProps, cx: Scope<OptionChainEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let columns: Vec<SharedString> = [copy::OC_CALL_BID(), copy::OC_CALL_ASK(), copy::OC_STRIKE(), copy::OC_PUT_BID(), copy::OC_PUT_ASK()].map(SharedString::from).to_vec();
            let items = move || props.expiries.with(|e| e.iter().map(|d| SelectItem::new(d.clone(), d.clone())).collect::<Vec<_>>());
            let chosen = move || props.expiries.with(|e| e.get(props.value.get() as usize).cloned());
            stack().variant(StackVariant::Column).size(props.size)
                .child(
                    select().label(copy::OC_EXPIRY()).items(Prop::bind(items)).value(Prop::bind(chosen)).placeholder(copy::OC_PICK()).size(props.size)
                        .on_change(move |d: &String| { let at = props.expiries.with_untracked(|e| e.iter().position(|x| x.as_str() == d.as_str()).unwrap_or_default()); cx.emit(OptionChainEvent::Expiry(at as u32)); })
                )
                .child(
                    data_table().label(copy::OC_TITLE()).columns(columns).rows(props.rows).empty(copy::OC_EMPTY()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { OptionChainVariant::Ledger => DataTableVariant::Ledger, OptionChainVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(OptionChainEvent::Select(*i)))
                )
        })
    })
}
