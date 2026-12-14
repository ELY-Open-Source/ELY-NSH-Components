//! 1144 NpsSurvey: generated from compose; renders and answers its checks.

use ely_nsh_saas::{nps_survey};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(nps_survey().product("Acme").on_dismiss(move || said.set("later".into())))))
}

#[test]
fn nps_survey_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ASK LATER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:later").unwrap(), "missing {}; on screen: {:?}", "text:said:later", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NP_ANCHORS".into(), "QV0S0 | QV0S1".into()), ("NP_ASK".into(), "QV1S0 {product}".into()), ("NP_DOWN".into(), "QV2S0 {delta}".into()), ("NP_FOLLOW".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("NP_LATER".into(), "QV4S0".into()), ("NP_PERIOD".into(), "QV5S0".into()), ("NP_SEND".into(), "QV6S0".into()), ("NP_TITLE".into(), "QV7S0".into()), ("NP_UP".into(), "QV8S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(nps_survey().product("Acme").on_dismiss(move || said.set("later".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(nps_survey().product("Acme").on_dismiss(move || said.set("later".into())))))
}

#[test]
fn nps_survey_overrides_copy() {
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
