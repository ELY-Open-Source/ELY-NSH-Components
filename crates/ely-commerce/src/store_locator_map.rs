//! 0622 StoreLocatorMap: stores plotted by their offset from you with a table of name, distance and hours beside; a row sets the store and shows its details. (compose bb3b4726)

use ely_nsh_base::{DataTableVariant, DescriptionListVariant, ScatterChartVariant, Size, StackVariant, TextVariant, data_table, description_list, scatter_chart, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoreLocatorMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoreLocatorMapProps {
    /// Each store's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each store's east and north offset in kilometres.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each store's hours today.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Each store's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// Outlined or striped table.
    #[prop(default)]
    pub variant: Prop<StoreLocatorMapVariant>,
}

/// The looks of [`StoreLocatorMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoreLocatorMapVariant {
    /// An outlined table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`StoreLocatorMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreLocatorMapEvent {
    /// A store was set as yours.
    #[args(index)]
    Pick(u32),
}

/// stores plotted by their offset from you with a table of name, distance and hours beside; a row sets the store and shows its details.
#[component]
pub fn StoreLocatorMap(props: StoreLocatorMapProps, cx: Scope<StoreLocatorMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(None::<u32>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let dist = move |i: usize| props.points.with(|p| p.get(i).map(|xy| xy.iter().map(|v| v * v).sum::<f64>().sqrt()).unwrap_or_default());
            let rows = move || props.names.get().into_iter().enumerate().map(|(i, n)| vec![n, SharedString::from(copy::SL_KM().replace("{km}", &format!("{:.1}", dist(i)))), props.hours.with(|h| h.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>();
            let detail = dynamic(move || match picked.get() {
                Some(i) => description_list().title(props.names.with(|n| n.get(i as usize).cloned().unwrap_or_default())).terms(split(copy::SL_TERMS()))
                    .details(vec![props.addresses.with(|a| a.get(i as usize).cloned().unwrap_or_default()), props.hours.with(|h| h.get(i as usize).cloned().unwrap_or_default())])
                    .variant(DescriptionListVariant::Rows).into_element(),
                None => text().text(copy::SL_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::SL_MAP()).series(split(copy::SL_SERIES())).units(split(copy::SL_UNITS())).variant(ScatterChartVariant::Scatter)
                        .points(Prop::bind(move || props.points.get().into_iter().map(|xy| [vec![0.0], xy].concat()).collect::<Vec<_>>()))
                )
                .child(
                    data_table().label(copy::SL_TABLE()).columns(split(copy::SL_COLUMNS())).rows(Prop::bind(rows)).empty(copy::SL_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { StoreLocatorMapVariant::Outline => DataTableVariant::Outline, StoreLocatorMapVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| { picked.set(Some(*i)); cx.emit(StoreLocatorMapEvent::Pick(*i)) })
                )
                .child(
                    detail
                )
        })
    })
}
