//! 1139 FeatureFlags: generated from compose; renders and answers its checks.

use ely_nsh_saas::{feature_flags};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feature_flags().flags(vec!["New editor".into()]).envs(vec!["Prod".into(), "Staging".into()]).on(vec![vec![], vec![0]]).rollout(vec![25.0]).on_toggle(move |e: &ely_nsh_saas::FeatureFlagsEvent| { let ely_nsh_saas::FeatureFlagsEvent::Toggle(n, f, v) = e; said.set(format!("flag {n} {f} {v}").into()) }))))
}

#[test]
fn feature_flags_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:New editor").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 0 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 0 0 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FF_CLEAR".into(), "QV0S0".into()), ("FF_ENV".into(), "QV1S0".into()), ("FF_FIND".into(), "QV2S0".into()), ("FF_FIND_HINT".into(), "QV3S0".into()), ("FF_OFF".into(), "QV4S0".into()), ("FF_ON".into(), "QV5S0".into()), ("FF_REACH".into(), "QV6S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feature_flags().flags(vec!["New editor".into()]).envs(vec!["Prod".into(), "Staging".into()]).on(vec![vec![], vec![0]]).rollout(vec![25.0]).on_toggle(move |e: &ely_nsh_saas::FeatureFlagsEvent| { let ely_nsh_saas::FeatureFlagsEvent::Toggle(n, f, v) = e; said.set(format!("flag {n} {f} {v}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(feature_flags().flags(vec!["New editor".into()]).envs(vec!["Prod".into(), "Staging".into()]).on(vec![vec![], vec![0]]).rollout(vec![25.0]).on_toggle(move |e: &ely_nsh_saas::FeatureFlagsEvent| { let ely_nsh_saas::FeatureFlagsEvent::Toggle(n, f, v) = e; said.set(format!("flag {n} {f} {v}").into()) }))))
}

#[test]
fn feature_flags_overrides_copy() {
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
