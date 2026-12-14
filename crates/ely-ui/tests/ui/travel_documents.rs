//! 1828 TravelDocuments: generated from compose; renders and answers its checks.

use ely_nsh_travel::{travel_documents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_documents().files(vec!["passport.pdf".into()]).sizes(vec![240000.0]).on_add(move || said.set("add".into())))))
}

#[test]
fn travel_documents_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/passport/i").unwrap(), "missing {}; on screen: {:?}", "text:/passport/i", app.screen().texts());
    app.press("text:ADD DOCUMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TO_ADD".into(), "QV0S0".into()), ("TO_EXPIRES".into(), "QV1S0".into()), ("TO_LABEL".into(), "QV2S0".into()), ("TO_WORDS".into(), "QV3S0 {name} | QV3S1 {name} | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5 | QV3S6 | QV3S7 | QV3S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_documents().files(vec!["passport.pdf".into()]).sizes(vec![240000.0]).on_add(move || said.set("add".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(travel_documents().files(vec!["passport.pdf".into()]).sizes(vec![240000.0]).on_add(move || said.set("add".into())))))
}

#[test]
fn travel_documents_overrides_copy() {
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
