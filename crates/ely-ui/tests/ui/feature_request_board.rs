//! 1158 FeatureRequestBoard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{feature_request_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(feature_request_board().titles(vec!["Dark mode".into(), "SAML".into()]).votes(vec![3, 40]).lanes(vec![0, 1]))))
}

#[test]
fn feature_request_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SAML (40)").unwrap(), "missing {}; on screen: {:?}", "text:SAML (40)", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FR_CARD".into(), "QV0S0 {title} {n}".into()), ("FR_EMPTY".into(), "QV1S0".into()), ("FR_LABEL".into(), "QV2S0".into()), ("FR_NEW".into(), "QV3S0".into()), ("FR_NEW_HINT".into(), "QV4S0".into()), ("FR_POST".into(), "QV5S0".into()), ("FR_SHIFT".into(), "QV6S0 {card} {column}".into()), ("FR_SORT".into(), "QV7S0".into()), ("FR_SORTS".into(), "QV8S0 | QV8S1".into()), ("FR_STAGES".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(feature_request_board().titles(vec!["Dark mode".into(), "SAML".into()]).votes(vec![3, 40]).lanes(vec![0, 1]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(feature_request_board().titles(vec!["Dark mode".into(), "SAML".into()]).votes(vec![3, 40]).lanes(vec![0, 1]))))
}

#[test]
fn feature_request_board_overrides_copy() {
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
