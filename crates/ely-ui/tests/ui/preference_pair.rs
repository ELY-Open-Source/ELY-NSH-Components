//! 2599 PreferencePair: generated from compose; renders and answers its checks.

use ely_nsh_ai::{PreferencePairEvent, preference_pair};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preference_pair().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).on_prefer(move |e: &PreferencePairEvent| { let PreferencePairEvent::Prefer(c, _) = e; said.set(format!("prefer {c}").into()) }))))
}

#[test]
fn preference_pair_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:A IS BETTER").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE VOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:prefer 0").unwrap(), "missing {}; on screen: {:?}", "text:said:prefer 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_CHOICE".into(), "QV0S0".into()), ("PP_CHOICES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PP_HANDLE".into(), "QV2S0".into()), ("PP_HINT".into(), "QV3S0".into()), ("PP_REASON".into(), "QV4S0".into()), ("PP_SIDES".into(), "QV5S0 | QV5S1".into()), ("PP_SUBMIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preference_pair().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).on_prefer(move |e: &PreferencePairEvent| { let PreferencePairEvent::Prefer(c, _) = e; said.set(format!("prefer {c}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preference_pair().prompt("Name a cat").answers(vec!["Miso".into(), "Cat".into()]).on_prefer(move |e: &PreferencePairEvent| { let PreferencePairEvent::Prefer(c, _) = e; said.set(format!("prefer {c}").into()) }))))
}

#[test]
fn preference_pair_overrides_copy() {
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
