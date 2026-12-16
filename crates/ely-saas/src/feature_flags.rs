//! 1139 FeatureFlags: switches for features under test: an environment picked, a search, and each flag's switch with what it does and the share of users it reaches. (compose ffc44666)

use ely_nsh_base::{BadgeVariant, Size, StackVariant, SwitchVariant, badge, search_field, segmented_control, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeatureFlags`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeatureFlagsProps {
    /// The flags.
    #[prop(default)]
    pub flags: Prop<Vec<SharedString>>,
    /// What each flag turns on.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// The environments.
    #[prop(default)]
    pub envs: Prop<Vec<SharedString>>,
    /// The flags on in each environment.
    #[prop(default)]
    pub on: Prop<Vec<Vec<u32>>>,
    /// The share of users each flag reaches, 0 to 100.
    #[prop(default)]
    pub rollout: Prop<Vec<f64>>,
    /// Filled or dot switches.
    #[prop(default)]
    pub variant: Prop<FeatureFlagsVariant>,
}

/// The looks of [`FeatureFlags`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeatureFlagsVariant {
    /// Filled.
    #[default]
    Fill,
    /// A dot.
    Dot,
}

/// What a [`FeatureFlags`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeatureFlagsEvent {
    /// A flag was switched.
    #[args(env, flag, on)]
    Toggle(u32, u32, bool),
}

/// switches for features under test: an environment picked, a search, and each flag's switch with what it does and the share of users it reaches.
#[component]
pub fn FeatureFlags(props: FeatureFlagsProps, cx: Scope<FeatureFlagsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let env = signal(0u32);
            let query = signal(String::new());
            let state = signal(None::<Vec<Vec<u32>>>);
            let all = move || state.get().unwrap_or_else(|| props.on.get());
            let rows = dynamic(move || { let lit = all().get(env.get() as usize).cloned().unwrap_or_default(); let q = query.get().to_lowercase();
                stack().variant(StackVariant::Column).children(props.flags.get().into_iter().enumerate().filter(|(_, f)| f.to_lowercase().contains(&q)).map(|(i, f)| {
                    let share = props.rollout.with(|r| r.get(i).copied().unwrap_or(0.0));
                    stack().variant(StackVariant::Row)
                        .child(switch().label(f).hint(props.hints.with(|h| h.get(i).cloned().unwrap_or_default())).on(copy::FF_ON()).off(copy::FF_OFF()).checked(lit.contains(&(i as u32))).size(Size::Small)
                            .variant(match props.variant.get() { FeatureFlagsVariant::Fill => SwitchVariant::Fill, FeatureFlagsVariant::Dot => SwitchVariant::Dot })
                            .on_change(move |v: &bool| { let mut a = all(); let e = env.get() as usize; if a.len() <= e { a.resize(e + 1, Vec::new()) } a[e].retain(|x| *x != i as u32); if *v { a[e].push(i as u32) } state.set(Some(a)); cx.emit(FeatureFlagsEvent::Toggle(env.get(), i as u32, *v)) }))
                        .child(badge().label(SharedString::from(copy::FF_REACH().replace("{n}", &format!("{share:.0}")))).variant(BadgeVariant::Outline).size(Size::Small)) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::FF_ENV()).items(props.envs).value(Prop::bind(move || env.get())).size(Size::Small).on_change(move |i: &u32| env.set(*i))
                        )
                        .child(
                            search_field().label(copy::FF_FIND()).placeholder(copy::FF_FIND_HINT()).clear(copy::FF_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                )
                .child(
                    rows
                )
        })
    })
}
