//! 1931 CallQuality: generated from compose; renders and answers its checks.

use ely_nsh_social::{call_quality};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_quality().bars(3).figures(vec!["42 ms".into(), "0.4%".into(), "1.2 Mb/s".into()]).on_details(move |v: &bool| said.set(format!("details {v}").into())))))
}

#[test]
fn call_quality_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOW STATS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:details true").unwrap(), "missing {}; on screen: {:?}", "text:said:details true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CQ_FIGURES".into(), "QV0S0".into()), ("CQ_HIDDEN".into(), "QV1S0".into()), ("CQ_HIDE".into(), "QV2S0".into()), ("CQ_LABEL".into(), "QV3S0".into()), ("CQ_SHOW".into(), "QV4S0".into()), ("CQ_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("CQ_VERDICTS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("CQ_WORDS".into(), "QV7S0 | QV7S1 {bars} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_quality().bars(3).figures(vec!["42 ms".into(), "0.4%".into(), "1.2 Mb/s".into()]).on_details(move |v: &bool| said.set(format!("details {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_quality().bars(3).figures(vec!["42 ms".into(), "0.4%".into(), "1.2 Mb/s".into()]).on_details(move |v: &bool| said.set(format!("details {v}").into())))))
}

#[test]
fn call_quality_overrides_copy() {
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
