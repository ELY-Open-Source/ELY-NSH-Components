//! 0579 SecurityCenter: generated from compose; renders and answers its checks.

use ely_nsh_banking::{security_center};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(security_center().passed(vec![0, 1, 2]).on_fix(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn security_center_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ENABLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fix 3").unwrap(), "missing {}; on screen: {:?}", "text:said:fix 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SE_CHECKS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("SE_FIX".into(), "QV1S0".into()), ("SE_OFF".into(), "QV2S0".into()), ("SE_OK".into(), "QV3S0".into()), ("SE_PERCENT".into(), "QV4S0 {value}".into()), ("SE_SCORE".into(), "QV5S0".into()), ("SE_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(security_center().passed(vec![0, 1, 2]).on_fix(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(security_center().passed(vec![0, 1, 2]).on_fix(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn security_center_overrides_copy() {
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
