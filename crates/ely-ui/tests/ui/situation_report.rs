//! 2464 SituationReport: generated from compose; renders and answers its checks.

use ely_nsh_gov::{situation_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(situation_report().title("Flood report 6").issued("Dec 9 18:00").sections(vec!["Summary".into(), "Needs".into()]).texts(vec!["Water falling.".into(), "More pumps.".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn situation_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Water falling.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Water falling.$/i", app.screen().texts());
    app.press("text:/^Needs$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^More pumps.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^More pumps.$/i", app.screen().texts());
    app.press("text:EXPORT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export").unwrap(), "missing {}; on screen: {:?}", "text:said:export", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_EXPORT".into(), "QV0S0".into()), ("SR_FIGURES".into(), "QV1S0".into()), ("SR_SECTIONS".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(situation_report().title("Flood report 6").issued("Dec 9 18:00").sections(vec!["Summary".into(), "Needs".into()]).texts(vec!["Water falling.".into(), "More pumps.".into()]).on_export(move || said.set("export".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(situation_report().title("Flood report 6").issued("Dec 9 18:00").sections(vec!["Summary".into(), "Needs".into()]).texts(vec!["Water falling.".into(), "More pumps.".into()]).on_export(move || said.set("export".into())))))
}

#[test]
fn situation_report_overrides_copy() {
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
