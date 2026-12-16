//! 1245 LoadBalancerConfig: a load balancer's setup: the balancing method as cards, the backend targets as slots to add, move and remove, the health check path and interval, and a save key. (compose 82517136)

use ely_nsh_base::{DynamicFieldListVariant, FormVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, Size, dynamic_field_list, form, number_field, radio_group, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoadBalancerConfig`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoadBalancerConfigProps {
    /// The backend targets, as host:port.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// The balancing method's index.
    #[prop(default)]
    pub method: Prop<u32>,
    /// The health check path.
    #[prop(default)]
    pub path: Prop<SharedString>,
    /// Seconds between health checks.
    #[prop(default)]
    pub interval: Prop<f64>,
    /// The setup is being saved.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<LoadBalancerConfigVariant>,
}

/// The looks of [`LoadBalancerConfig`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoadBalancerConfigVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`LoadBalancerConfig`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoadBalancerConfigEvent {
    /// The setup was saved.
    #[args(method, targets, path, interval)]
    Save(u32, Vec<String>, String, u32),
}

/// a load balancer's setup: the balancing method as cards, the backend targets as slots to add, move and remove, the health check path and interval, and a save key.
#[component]
pub fn LoadBalancerConfig(props: LoadBalancerConfigProps, cx: Scope<LoadBalancerConfigEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(props.method.get_untracked());
            effect(move || method.set(props.method.get()));
            let targets = signal(props.targets.get_untracked().iter().map(|x| x.to_string()).collect::<Vec<_>>());
            effect(move || targets.set(props.targets.get().iter().map(|x| x.to_string()).collect::<Vec<_>>()));
            let path = signal(props.path.get_untracked().to_string());
            effect(move || path.set(props.path.get().to_string()));
            let every = signal(props.interval.get_untracked());
            effect(move || every.set(props.interval.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::LB_TITLE()).submit(copy::LB_SAVE()).reset("").message("").invalid(false).loading(props.loading)
                .variant(Prop::bind(move || match props.variant.get() { LoadBalancerConfigVariant::Sheet => FormVariant::Sheet, LoadBalancerConfigVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(LoadBalancerConfigEvent::Save(method.get(), targets.get(), path.get(), every.get() as u32)))
                .child(
                    radio_group().label(copy::LB_METHOD()).items(split(copy::LB_METHODS())).hints(split(copy::LB_METHOD_HINTS())).value(props.method).variant(RadioGroupVariant::Card).size(Size::Small).on_change(move |i: &u32| method.set(*i))
                )
                .child(
                    dynamic_field_list().title(copy::LB_TARGETS()).item_label(copy::LB_TARGET()).items(props.targets).max(16).add(copy::LB_ADD()).limit(copy::LB_LIMIT()).actions(split(copy::LB_ACTIONS())).variant(DynamicFieldListVariant::Rows)
                        .on_change(move |v: &Vec<String>| targets.set(v.clone()))
                )
                .child(
                    text_field().label(copy::LB_PATH()).value(props.path).placeholder(copy::LB_PATH_HINT()).size(Size::Small).on_change(move |v: &String| path.set(v.clone()))
                )
                .child(
                    number_field().label(copy::LB_INTERVAL()).hint(copy::LB_INTERVAL_HINT()).value(props.interval).range(NumberRange::new(1.0, 300.0, 1.0)).units(split(copy::LB_UNITS())).variant(NumberFieldVariant::Unit).size(Size::Small).on_change(move |v: &f64| every.set(*v))
                )
        })
    })
}
