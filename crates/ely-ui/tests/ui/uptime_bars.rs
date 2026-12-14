//! 1212 UptimeBars: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{uptime_bars};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(uptime_bars().services(vec!["API".into()]).uptime(vec![vec![100.0, 99.0]]))))
}

#[test]
fn uptime_bars_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:API").unwrap(), "missing {}; on screen: {:?}", "text:API", app.screen().texts());
    assert!(app.screen().matches("text:/99.50/").unwrap(), "missing {}; on screen: {:?}", "text:/99.50/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UB_AVG".into(), "QV0S0 {value}".into()), ("UB_SPAN".into(), "QV1S0".into()), ("UB_SPANS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("UB_TREND".into(), "QV3S0".into()), ("UB_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(uptime_bars().services(vec!["API".into()]).uptime(vec![vec![100.0, 99.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(uptime_bars().services(vec!["API".into()]).uptime(vec![vec![100.0, 99.0]]))))
}

#[test]
fn uptime_bars_overrides_copy() {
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
