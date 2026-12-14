//! 0435 SentimentGauge: generated from compose; renders and answers its checks.

use ely_nsh_finance::{sentiment_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sentiment_gauge().value(72.0).history(vec![50.0, 60.0, 72.0])))
}

#[test]
fn sentiment_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Market sentiment 72.0 pts").unwrap(), "missing {}; on screen: {:?}", "label:Market sentiment 72.0 pts", app.screen().texts());
    assert!(app.screen().matches("text:Greed").unwrap(), "missing {}; on screen: {:?}", "text:Greed", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SG_HISTORY".into(), "QV0S0".into()), ("SG_SCALE".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SG_TITLE".into(), "QV2S0".into()), ("SG_ZONES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sentiment_gauge().value(72.0).history(vec![50.0, 60.0, 72.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sentiment_gauge().value(72.0).history(vec![50.0, 60.0, 72.0])))
}

#[test]
fn sentiment_gauge_overrides_copy() {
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
