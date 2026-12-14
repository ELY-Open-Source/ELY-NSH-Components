//! 2022 CreatorAnalytics: generated from compose; renders and answers its checks.

use ely_nsh_media::{creator_analytics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(creator_analytics().values(vec!["12K".into()]).on_span(move |i: &u32| said.set(format!("span {i}").into())))))
}

#[test]
fn creator_analytics_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:span 2").unwrap(), "missing {}; on screen: {:?}", "text:said:span 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_DOWN".into(), "QV0S0 {delta}".into()), ("CR_METRICS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("CR_SPAN".into(), "QV2S0".into()), ("CR_SPANS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("CR_UP".into(), "QV4S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(creator_analytics().values(vec!["12K".into()]).on_span(move |i: &u32| said.set(format!("span {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(creator_analytics().values(vec!["12K".into()]).on_span(move |i: &u32| said.set(format!("span {i}").into())))))
}

#[test]
fn creator_analytics_overrides_copy() {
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
