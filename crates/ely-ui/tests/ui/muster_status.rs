//! 2274 MusterStatus: generated from compose; renders and answers its checks.

use ely_nsh_industry::{muster_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(muster_status().total(150).safe(147).missing(vec!["J. Park".into()]).on_found(move |i: &u32| said.set(format!("found {i}").into())))))
}

#[test]
fn muster_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^J\\. Park$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:found 0").unwrap(), "missing {}; on screen: {:?}", "text:said:found 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MU_ACCOUNTED".into(), "QV0S0".into()), ("MU_ALL_FOUND".into(), "QV1S0".into()), ("MU_COUNTS".into(), "QV2S0".into()), ("MU_MISSING".into(), "QV3S0".into()), ("MU_PERCENT".into(), "QV4S0 {value}".into()), ("MU_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(muster_status().total(150).safe(147).missing(vec!["J. Park".into()]).on_found(move |i: &u32| said.set(format!("found {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(muster_status().total(150).safe(147).missing(vec!["J. Park".into()]).on_found(move |i: &u32| said.set(format!("found {i}").into())))))
}

#[test]
fn muster_status_overrides_copy() {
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
