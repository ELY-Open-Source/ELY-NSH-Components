//! 0963 WordCloud: generated from compose; renders and answers its checks.

use ely_nsh_education::{word_cloud};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(word_cloud().prompt("One word for photosynthesis").words(vec!["light".into(), "sugar".into()]).counts(vec![9.0, 4.0])))
}

#[test]
fn word_cloud_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:One word for photosynthesis").unwrap(), "missing {}; on screen: {:?}", "text:One word for photosynthesis", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_FIELD".into(), "QV0S0".into()), ("WC_HINT".into(), "QV1S0".into()), ("WC_LABEL".into(), "QV2S0".into()), ("WC_SEND".into(), "QV3S0".into()), ("WC_SENT".into(), "QV4S0".into()), ("WC_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(word_cloud().prompt("One word for photosynthesis").words(vec!["light".into(), "sugar".into()]).counts(vec![9.0, 4.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(word_cloud().prompt("One word for photosynthesis").words(vec!["light".into(), "sugar".into()]).counts(vec![9.0, 4.0])))
}

#[test]
fn word_cloud_overrides_copy() {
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
