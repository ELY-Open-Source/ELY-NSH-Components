//! 0943 VocabularyCard: generated from compose; renders and answers its checks.

use ely_nsh_education::{vocabulary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vocabulary_card().word("ephemeral").sound("/ɪˈfem(ə)rəl/").facts(vec!["adjective".into(), "lasting a short time".into()]).on_listen(move || said.set("listen".into()))))
}

#[test]
fn vocabulary_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EPHEMERAL").unwrap(), "missing {}; on screen: {:?}", "text:EPHEMERAL", app.screen().texts());
    app.press("label:Play pronunciation").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen").unwrap(), "missing {}; on screen: {:?}", "text:said:listen", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_LISTEN".into(), "QV0S0".into()), ("VC_SAVE".into(), "QV1S0".into()), ("VC_TERMS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("VC_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vocabulary_card().word("ephemeral").sound("/ɪˈfem(ə)rəl/").facts(vec!["adjective".into(), "lasting a short time".into()]).on_listen(move || said.set("listen".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(vocabulary_card().word("ephemeral").sound("/ɪˈfem(ə)rəl/").facts(vec!["adjective".into(), "lasting a short time".into()]).on_listen(move || said.set("listen".into()))))
}

#[test]
fn vocabulary_card_overrides_copy() {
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
