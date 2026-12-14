//! 2227 CycleTimeChart: generated from compose; renders and answers its checks.

use ely_nsh_industry::{cycle_time_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cycle_time_chart().stations(vec!["Weld".into(), "Paint".into()]).samples(vec![vec![50.0, 54.0], vec![62.0, 66.0]]).takt(58.0))))
}

#[test]
fn cycle_time_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/58\\.0/").unwrap(), "missing {}; on screen: {:?}", "label:/58\\.0/", app.screen().texts());
    assert!(app.screen().matches("text:/1/").unwrap(), "missing {}; on screen: {:?}", "text:/1/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_OVER".into(), "QV0S0 {n}".into()), ("CT_SECONDS".into(), "QV1S0".into()), ("CT_TAKT".into(), "QV2S0".into()), ("CT_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cycle_time_chart().stations(vec!["Weld".into(), "Paint".into()]).samples(vec![vec![50.0, 54.0], vec![62.0, 66.0]]).takt(58.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cycle_time_chart().stations(vec!["Weld".into(), "Paint".into()]).samples(vec![vec![50.0, 54.0], vec![62.0, 66.0]]).takt(58.0))))
}

#[test]
fn cycle_time_chart_overrides_copy() {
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
