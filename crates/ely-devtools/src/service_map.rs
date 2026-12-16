//! 1203 ServiceMap: how services call each other: the calls as flows between services, and the services listed with their error rates. (compose 82517136)

use ely_nsh_base::{ListVariant, SankeyChartVariant, Size, StackVariant, list, sankey_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceMapProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// The calls: `[caller, callee, calls per minute]`.
    #[prop(default)]
    pub calls: Prop<Vec<Vec<f64>>>,
    /// Each service's error rate in percent.
    #[prop(default)]
    pub errors: Prop<Vec<f64>>,
    /// Flows or ruled.
    #[prop(default)]
    pub variant: Prop<ServiceMapVariant>,
}

/// The looks of [`ServiceMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceMapVariant {
    /// Flows.
    #[default]
    Flow,
    /// Ruled.
    Ruled,
}

/// What a [`ServiceMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceMapEvent {
    /// A service was opened.
    #[args(service)]
    Select(u32),
}

/// how services call each other: the calls as flows between services, and the services listed with their error rates.
#[component]
pub fn ServiceMap(props: ServiceMapProps, cx: Scope<ServiceMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    sankey_chart().label(copy::SV_LABEL()).nodes(props.services).links(props.calls).unit(copy::SV_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ServiceMapVariant::Flow => SankeyChartVariant::Flow, ServiceMapVariant::Ruled => SankeyChartVariant::Ruled }))
                )
                .child(
                    list().label(copy::SV_LIST()).items(props.services).empty(copy::SV_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .descriptions(Prop::bind(move || props.errors.with(|e| e.iter().map(|x| SharedString::from(copy::SV_ERRORS().replace("{rate}", &format!("{x:.1}")))).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| cx.emit(ServiceMapEvent::Select(*i)))
                )
        })
    })
}
