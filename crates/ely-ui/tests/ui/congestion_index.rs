//! 2473 CongestionIndex: generated from compose; renders and answers its checks.

use ely_nsh_gov::{congestion_index};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(congestion_index().index(6.4).change("+0.8").today(vec![3.0, 6.4]).usual(vec![3.2, 5.1]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn congestion_index_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^6.4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^6.4$/i", app.screen().texts());
    assert!(app.screen().matches("text:HEAVY").unwrap(), "missing {}; on screen: {:?}", "text:HEAVY", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_DAY".into(), "QV0S0".into()), ("CI_DOWN".into(), "QV1S0 {delta}".into()), ("CI_INDEX".into(), "QV2S0".into()), ("CI_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CI_PERIOD".into(), "QV4S0".into()), ("CI_SERIES".into(), "QV5S0 | QV5S1".into()), ("CI_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(congestion_index().index(6.4).change("+0.8").today(vec![3.0, 6.4]).usual(vec![3.2, 5.1]).hours(vec!["07".into(), "08".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(congestion_index().index(6.4).change("+0.8").today(vec![3.0, 6.4]).usual(vec![3.2, 5.1]).hours(vec!["07".into(), "08".into()]))))
}

#[test]
fn congestion_index_overrides_copy() {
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
