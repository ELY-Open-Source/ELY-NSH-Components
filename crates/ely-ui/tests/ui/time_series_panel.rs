//! 1198 TimeSeriesPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{time_series_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(time_series_panel().title("Latency").series(vec!["p50".into(), "p95".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 12.0], vec![30.0, 40.0]]).unit("ms"))))
}

#[test]
fn time_series_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.0 ms").unwrap(), "missing {}; on screen: {:?}", "text:12.0 ms", app.screen().texts());
    app.press("text:P50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:40.0 ms").unwrap(), "missing {}; on screen: {:?}", "text:40.0 ms", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_ACTIONS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("TS_HIDDEN".into(), "QV1S0".into()), ("TS_LEGEND".into(), "QV2S0".into()), ("TS_MENU".into(), "QV3S0".into()), ("TS_MORE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(time_series_panel().title("Latency").series(vec!["p50".into(), "p95".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 12.0], vec![30.0, 40.0]]).unit("ms"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(time_series_panel().title("Latency").series(vec!["p50".into(), "p95".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 12.0], vec![30.0, 40.0]]).unit("ms"))))
}

#[test]
fn time_series_panel_overrides_copy() {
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
