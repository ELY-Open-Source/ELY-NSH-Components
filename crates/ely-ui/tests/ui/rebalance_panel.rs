//! 0410 RebalancePanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{rebalance_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(rebalance_panel().holdings(vec!["VTI".into(), "BND".into()]).weights(vec![70.0, 30.0]).value(1000.0).on_run(move |t: &Vec<f64>| said.set(format!("run {}", t.len()).into())))))
}

#[test]
fn rebalance_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:VTI").unwrap(), "missing {}; on screen: {:?}", "label:VTI", app.screen().texts());
    app.press("text:SUBMIT REBALANCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 2").unwrap(), "missing {}; on screen: {:?}", "text:said:run 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_BUY".into(), "QV0S0".into()), ("RB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RB_FADER_LABELS".into(), "QV2S0 | QV2S1 {value}".into()), ("RB_RUN".into(), "QV3S0".into()), ("RB_SELL".into(), "QV4S0".into()), ("RB_SUM".into(), "QV5S0".into()), ("RB_SUM_OFF".into(), "QV6S0".into()), ("RB_SUM_OK".into(), "QV7S0".into()), ("RB_TARGETS".into(), "QV8S0".into()), ("RB_TITLE".into(), "QV9S0".into()), ("RB_TRADES".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(rebalance_panel().holdings(vec!["VTI".into(), "BND".into()]).weights(vec![70.0, 30.0]).value(1000.0).on_run(move |t: &Vec<f64>| said.set(format!("run {}", t.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(rebalance_panel().holdings(vec!["VTI".into(), "BND".into()]).weights(vec![70.0, 30.0]).value(1000.0).on_run(move |t: &Vec<f64>| said.set(format!("run {}", t.len()).into())))))
}

#[test]
fn rebalance_panel_overrides_copy() {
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
