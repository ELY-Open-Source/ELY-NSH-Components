//! 1178 PipelineGraph: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{pipeline_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_graph().stages(vec!["Build".into(), "Test".into()]).jobs(vec!["compile".into(), "unit".into()]).lanes(vec![0, 1]).states(vec![0, 1]).on_job(move |i: &u32| said.set(format!("job {i}").into())))))
}

#[test]
fn pipeline_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:job 1").unwrap(), "missing {}; on screen: {:?}", "text:said:job 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PG_DONE".into(), "QV0S0 {step}".into()), ("PG_EMPTY".into(), "QV1S0".into()), ("PG_JOBS".into(), "QV2S0 {n}".into()), ("PG_LABEL".into(), "QV3S0".into()), ("PG_STATES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("PG_STEP".into(), "QV5S0 {n} {total} {step}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_graph().stages(vec!["Build".into(), "Test".into()]).jobs(vec!["compile".into(), "unit".into()]).lanes(vec![0, 1]).states(vec![0, 1]).on_job(move |i: &u32| said.set(format!("job {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pipeline_graph().stages(vec!["Build".into(), "Test".into()]).jobs(vec!["compile".into(), "unit".into()]).lanes(vec![0, 1]).states(vec![0, 1]).on_job(move |i: &u32| said.set(format!("job {i}").into())))))
}

#[test]
fn pipeline_graph_overrides_copy() {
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
