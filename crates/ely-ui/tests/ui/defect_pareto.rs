//! 2244 DefectPareto: generated from compose; renders and answers its checks.

use ely_nsh_industry::{defect_pareto};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_pareto().defects(vec!["Scratch".into(), "Dent".into()]).counts(vec![60.0, 40.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn defect_pareto_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^60%$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^60%$/i", app.screen().texts());
    app.press("text:Dent").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("DF_EMPTY".into(), "QV1S0".into()), ("DF_SORT".into(), "QV2S0 {column}".into()), ("DF_TABLE".into(), "QV3S0".into()), ("DF_TITLE".into(), "QV4S0".into()), ("DF_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_pareto().defects(vec!["Scratch".into(), "Dent".into()]).counts(vec![60.0, 40.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(defect_pareto().defects(vec!["Scratch".into(), "Dent".into()]).counts(vec![60.0, 40.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn defect_pareto_overrides_copy() {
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
