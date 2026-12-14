//! 0888 AudiogramChart: generated from compose; renders and answers its checks.

use ely_nsh_medical::{audiogram_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(audiogram_chart().frequencies(vec!["500".into(), "1k".into()]).right(vec![10.0, 20.0]).left(vec![30.0, 50.0])))
}

#[test]
fn audiogram_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^15 DB/").unwrap(), "missing {}; on screen: {:?}", "text:/^15 DB/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_AVERAGES".into(), "QV0S0".into()), ("AU_BANDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("AU_CHART".into(), "QV2S0".into()), ("AU_DB".into(), "QV3S0".into()), ("AU_EARS".into(), "QV4S0 | QV4S1".into()), ("AU_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(audiogram_chart().frequencies(vec!["500".into(), "1k".into()]).right(vec![10.0, 20.0]).left(vec![30.0, 50.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(audiogram_chart().frequencies(vec!["500".into(), "1k".into()]).right(vec![10.0, 20.0]).left(vec![30.0, 50.0])))
}

#[test]
fn audiogram_chart_overrides_copy() {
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
