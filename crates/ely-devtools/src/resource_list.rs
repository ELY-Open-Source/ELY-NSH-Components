//! 1235 ResourceList: a project's cloud resources: a find field, chips to keep some kinds, the resources as a table of name, kind, region and state, and a count of what shows. (compose 849b3d11)

use ely_nsh_base::{ChipSelectVariant, DataTableVariant, Size, StackVariant, TextVariant, chip_select, data_table, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResourceList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResourceListProps {
    /// The resources.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each one's region.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each one: 0 running, 1 stopped, 2 failing.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<ResourceListVariant>,
}

/// The looks of [`ResourceList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResourceListVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ResourceList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ResourceListEvent {
    /// A resource was opened.
    #[args(resource)]
    Select(u32),
}

/// a project's cloud resources: a find field, chips to keep some kinds, the resources as a table of name, kind, region and state, and a count of what shows.
#[component]
pub fn ResourceList(props: ResourceListProps, cx: Scope<ResourceListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let kinds = move || props.kinds.with(|k| k.iter().enumerate().filter(|(i, x)| !k[..*i].contains(x)).map(|(_, x)| x.clone()).collect::<Vec<_>>());
            let keep = move || props.names.with(|n| props.kinds.with(|k| (0..n.len()).filter(|i| query.with(|q| n[*i].to_lowercase().contains(&q.to_lowercase())) && picked.with(|p| p.is_empty() || p.iter().any(|x| k.get(*i).is_some_and(|y| x.as_str() == y.as_ref())))).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::RX_FIND()).placeholder(copy::RX_FIND_HINT()).clear(copy::RX_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    chip_select().label(copy::RX_KINDS()).items(Prop::bind(kinds)).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    data_table().label(copy::RX_LABEL()).columns(Prop::bind(move || ely_nsh_base::copy::parts(copy::RX_COLUMNS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).empty(copy::RX_EMPTY()).sort(copy::RX_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.names.with(|n| props.kinds.with(|k| props.regions.with(|r| props.states.with(|s| keep().into_iter().map(|i| vec![n[i].clone(), pick(k, i), pick(r, i), SharedString::from(ely_nsh_base::copy::parts(copy::RX_STATES()).into_iter().nth(s.get(i).copied().unwrap_or(1).min(2) as usize).unwrap_or_default())]).collect::<Vec<_>>()))))))
                        .variant(Prop::bind(move || match props.variant.get() { ResourceListVariant::Outline => DataTableVariant::Outline, ResourceListVariant::Striped => DataTableVariant::Striped, ResourceListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(ResourceListEvent::Select(*x as u32)) } })
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::RX_COUNT().replace("{n}", &keep().len().to_string()))))
                )
        })
    })
}
