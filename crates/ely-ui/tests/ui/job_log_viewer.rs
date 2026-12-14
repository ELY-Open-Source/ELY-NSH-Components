//! 1180 JobLogViewer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{job_log_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(job_log_viewer().steps(vec!["Checkout".into(), "Build".into()]).states(vec![0, 2]).logs(vec!["INFO: cloned".into(), "ERROR: link failed".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn job_log_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BUILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:step 1").unwrap(), "missing {}; on screen: {:?}", "text:said:step 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("JL_FILTER_HINT".into(), "QV0S0".into()), ("JL_FOLLOW".into(), "QV1S0".into()), ("JL_LABEL".into(), "QV2S0".into()), ("JL_LEVELS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("JL_NONE".into(), "QV4S0".into()), ("JL_PAUSED".into(), "QV5S0".into()), ("JL_STATES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("JL_STEPS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(job_log_viewer().steps(vec!["Checkout".into(), "Build".into()]).states(vec![0, 2]).logs(vec!["INFO: cloned".into(), "ERROR: link failed".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(job_log_viewer().steps(vec!["Checkout".into(), "Build".into()]).states(vec![0, 2]).logs(vec!["INFO: cloned".into(), "ERROR: link failed".into()]).on_step(move |i: &u32| said.set(format!("step {i}").into())))))
}

#[test]
fn job_log_viewer_overrides_copy() {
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
