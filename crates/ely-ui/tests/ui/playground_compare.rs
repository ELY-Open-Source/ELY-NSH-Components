//! 2587 PlaygroundCompare: generated from compose; renders and answers its checks.

use ely_nsh_ai::{playground_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playground_compare().models(vec!["Atlas".into(), "Lumen".into()]).outputs(vec!["Take the 9:10".into(), "Fly at noon".into()]).latencies(vec![1.2, 0.8]))))
}

#[test]
fn playground_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Fly at noon").unwrap(), "missing {}; on screen: {:?}", "text:Fly at noon", app.screen().texts());
    assert!(app.screen().matches("text:/Lumen/i >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:/Lumen/i >> nth=0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PG_HANDLE".into(), "QV0S0".into()), ("PG_HINT".into(), "QV1S0".into()), ("PG_LATENCY".into(), "QV2S0".into()), ("PG_PROMPT".into(), "QV3S0".into()), ("PG_SECONDS".into(), "QV4S0".into()), ("PG_SERIES".into(), "QV5S0".into()), ("PG_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 {n} {max} | QV6S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playground_compare().models(vec!["Atlas".into(), "Lumen".into()]).outputs(vec!["Take the 9:10".into(), "Fly at noon".into()]).latencies(vec![1.2, 0.8]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(playground_compare().models(vec!["Atlas".into(), "Lumen".into()]).outputs(vec!["Take the 9:10".into(), "Fly at noon".into()]).latencies(vec![1.2, 0.8]))))
}

#[test]
fn playground_compare_overrides_copy() {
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
