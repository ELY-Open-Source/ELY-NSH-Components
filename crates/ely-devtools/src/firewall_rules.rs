//! 1251 FirewallRules: a firewall's rules: a switch between inbound and outbound, those rules as a table of port, source and action, and a row to add a rule. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, DataTableVariant, RadioGroupVariant, Size, StackVariant, button, data_table, radio_group, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FirewallRules`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FirewallRulesProps {
    /// Each rule: 0 inbound, 1 outbound.
    #[prop(default)]
    pub directions: Prop<Vec<u32>>,
    /// Each rule's ports.
    #[prop(default)]
    pub ports: Prop<Vec<SharedString>>,
    /// Each rule's source or destination range.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each rule: 0 allow, 1 deny.
    #[prop(default)]
    pub actions: Prop<Vec<u32>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<FirewallRulesVariant>,
}

/// The looks of [`FirewallRules`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FirewallRulesVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`FirewallRules`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FirewallRulesEvent {
    /// A rule was added.
    #[args(direction, ports, source, action)]
    Add(u32, String, String, u32),
    /// A rule was picked.
    #[args(rule)]
    Select(u32),
}

/// a firewall's rules: a switch between inbound and outbound, those rules as a table of port, source and action, and a row to add a rule.
#[component]
pub fn FirewallRules(props: FirewallRulesProps, cx: Scope<FirewallRulesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let way = signal(0u32);
            let verdict = signal(0u32);
            let port = signal(String::new());
            let source = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.directions.with(|d| (0..d.len()).filter(|i| d[*i] == way.get()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::FW_WAY()).items(split(copy::FW_WAYS())).value(Prop::bind(move || way.get())).size(Size::Small).on_change(move |i: &u32| way.set(*i))
                )
                .child(
                    data_table().label(copy::FW_LABEL()).columns(split(copy::FW_COLUMNS())).empty(copy::FW_EMPTY()).sort(copy::FW_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.ports.with(|p| props.sources.with(|s| props.actions.with(|a| keep().into_iter().map(|i| vec![p.get(i).cloned().unwrap_or_default(), s.get(i).cloned().unwrap_or_default(), SharedString::from(ely_nsh_base::copy::parts(copy::FW_VERDICTS()).into_iter().nth(a.get(i).copied().unwrap_or(0).min(1) as usize).unwrap_or_default())]).collect::<Vec<_>>())))))
                        .variant(Prop::bind(move || match props.variant.get() { FirewallRulesVariant::Outline => DataTableVariant::Outline, FirewallRulesVariant::Striped => DataTableVariant::Striped, FirewallRulesVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(FirewallRulesEvent::Select(*x as u32)) } })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::FW_PORT()).placeholder(copy::FW_PORT_HINT()).size(Size::Small).on_change(move |v: &String| port.set(v.clone()))
                        )
                        .child(
                            text_field().label(copy::FW_SOURCE()).placeholder(copy::FW_SOURCE_HINT()).size(Size::Small).on_change(move |v: &String| source.set(v.clone()))
                        )
                        .child(
                            radio_group().label(copy::FW_ACTION()).items(split(copy::FW_VERDICTS())).value(Prop::bind(move || verdict.get())).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| verdict.set(*i))
                        )
                        .child(
                            button().label(copy::FW_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(FirewallRulesEvent::Add(way.get(), port.get(), source.get(), verdict.get())))
                        )
                )
        })
    })
}
