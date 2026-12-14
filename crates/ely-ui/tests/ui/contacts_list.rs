//! 1666 ContactsList: generated from compose; renders and answers its checks.

use ely_nsh_car::{contacts_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contacts_list().names(vec!["Ada".into(), "Ben".into()]).numbers(vec!["1".into(), "2".into()]))))
}

#[test]
fn contacts_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ben/i").unwrap(), "missing {}; on screen: {:?}", "text:/ben/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_CLEAR".into(), "QV0S0".into()), ("CL_EMPTY".into(), "QV1S0".into()), ("CL_LABEL".into(), "QV2S0".into()), ("CL_PLACEHOLDER".into(), "QV3S0".into()), ("CL_SEARCH".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contacts_list().names(vec!["Ada".into(), "Ben".into()]).numbers(vec!["1".into(), "2".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contacts_list().names(vec!["Ada".into(), "Ben".into()]).numbers(vec!["1".into(), "2".into()]))))
}

#[test]
fn contacts_list_overrides_copy() {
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
