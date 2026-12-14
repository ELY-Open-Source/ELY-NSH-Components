//! 2573 VectorSearchTest: generated from compose; renders and answers its checks.

use ely_nsh_ai::{vector_search_test};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vector_search_test().collections(vec!["docs".into()]).points(vec![vec![0.0, 0.1, 0.2], vec![1.0, 0.3, 0.1]]).results(vec!["Refund policy".into()]).scores(vec!["0.91".into()]))))
}

#[test]
fn vector_search_test_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Refund policy$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Refund policy$/i", app.screen().texts());
    assert!(app.screen().matches("text:0.91").unwrap(), "missing {}; on screen: {:?}", "text:0.91", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VS_AXES".into(), "QV0S0 | QV0S1".into()), ("VS_CLEAR".into(), "QV1S0".into()), ("VS_EMPTY".into(), "QV2S0".into()), ("VS_HINT".into(), "QV3S0".into()), ("VS_MAP".into(), "QV4S0".into()), ("VS_RECENT".into(), "QV5S0".into()), ("VS_RESULTS".into(), "QV6S0".into()), ("VS_SCOPES".into(), "QV7S0".into()), ("VS_SEARCH".into(), "QV8S0".into()), ("VS_SERIES".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vector_search_test().collections(vec!["docs".into()]).points(vec![vec![0.0, 0.1, 0.2], vec![1.0, 0.3, 0.1]]).results(vec!["Refund policy".into()]).scores(vec!["0.91".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vector_search_test().collections(vec!["docs".into()]).points(vec![vec![0.0, 0.1, 0.2], vec![1.0, 0.3, 0.1]]).results(vec!["Refund policy".into()]).scores(vec!["0.91".into()]))))
}

#[test]
fn vector_search_test_overrides_copy() {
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
