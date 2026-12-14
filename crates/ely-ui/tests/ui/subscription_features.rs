//! 1726 SubscriptionFeatures: generated from compose; renders and answers its checks.

use ely_nsh_car::{subscription_features};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subscription_features().features(vec!["Heated rear seats".into()]).prices(vec!["£5 a month".into()]).states(vec![1]).on_subscribe(move |i: &u32| said.set(format!("subscribe {i}").into())))))
}

#[test]
fn subscription_features_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBSCRIBE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:subscribe 0").unwrap(), "missing {}; on screen: {:?}", "text:said:subscribe 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SF_STATES".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SF_SUBSCRIBE".into(), "QV1S0".into()), ("SF_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subscription_features().features(vec!["Heated rear seats".into()]).prices(vec!["£5 a month".into()]).states(vec![1]).on_subscribe(move |i: &u32| said.set(format!("subscribe {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(subscription_features().features(vec!["Heated rear seats".into()]).prices(vec!["£5 a month".into()]).states(vec![1]).on_subscribe(move |i: &u32| said.set(format!("subscribe {i}").into())))))
}

#[test]
fn subscription_features_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
