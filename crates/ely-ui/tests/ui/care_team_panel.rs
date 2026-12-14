//! 0873 CareTeamPanel: generated from compose; renders and answers its checks.

use ely_nsh_medical::{care_team_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(care_team_panel().names(vec!["Dr. Lund".into()]).roles(vec!["Attending".into()]).statuses(vec![0]).on_message(move || said.set("message".into()))))
}

#[test]
fn care_team_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Attending").unwrap(), "missing {}; on screen: {:?}", "text:Attending", app.screen().texts());
    app.press("text:MESSAGE TEAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message").unwrap(), "missing {}; on screen: {:?}", "text:said:message", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_EMPTY".into(), "QV0S0".into()), ("CT_FACES".into(), "QV1S0".into()), ("CT_MESSAGE".into(), "QV2S0".into()), ("CT_ROLES".into(), "QV3S0".into()), ("CT_TITLE".into(), "QV4S0".into()), ("CT_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(care_team_panel().names(vec!["Dr. Lund".into()]).roles(vec!["Attending".into()]).statuses(vec![0]).on_message(move || said.set("message".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(care_team_panel().names(vec!["Dr. Lund".into()]).roles(vec!["Attending".into()]).statuses(vec![0]).on_message(move || said.set("message".into()))))
}

#[test]
fn care_team_panel_overrides_copy() {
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
