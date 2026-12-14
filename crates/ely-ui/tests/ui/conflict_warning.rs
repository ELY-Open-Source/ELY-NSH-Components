//! 1593 ConflictWarning: generated from compose; renders and answers its checks.

use ely_nsh_home::{conflict_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conflict_warning().device("Hall light").on_resolve(move |k: &u32| said.set(format!("keep {k}").into())))))
}

#[test]
fn conflict_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keep 2").unwrap(), "missing {}; on screen: {:?}", "text:said:keep 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CW_ACTIONS".into(), "QV0S0".into()), ("CW_BODY".into(), "QV1S0 {device}".into()), ("CW_EMPTY".into(), "QV2S0".into()), ("CW_KEYS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("CW_LIST".into(), "QV4S0".into()), ("CW_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conflict_warning().device("Hall light").on_resolve(move |k: &u32| said.set(format!("keep {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conflict_warning().device("Hall light").on_resolve(move |k: &u32| said.set(format!("keep {k}").into())))))
}

#[test]
fn conflict_warning_overrides_copy() {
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
