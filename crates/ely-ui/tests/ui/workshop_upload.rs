//! 2184 WorkshopUpload: generated from compose; renders and answers its checks.

use ely_nsh_game::{workshop_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workshop_upload().on_choose(move || said.set("choose".into())))))
}

#[test]
fn workshop_upload_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD FILES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WU_ABOUT".into(), "QV0S0".into()), ("WU_ABOUT_HINT".into(), "QV1S0".into()), ("WU_ADD_TAG".into(), "QV2S0".into()), ("WU_FILES".into(), "QV3S0".into()), ("WU_FILE_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {name} | QV4S4 {name} {limit} | QV4S5 {n} | QV4S6 | QV4S7 | QV4S8 | QV4S9".into()), ("WU_NAME".into(), "QV5S0".into()), ("WU_NAME_HINT".into(), "QV6S0".into()), ("WU_REMOVE_TAG".into(), "QV7S0 {tag}".into()), ("WU_SEEN".into(), "QV8S0".into()), ("WU_SEEN_BY".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("WU_TAGS".into(), "QV10S0".into()), ("WU_TAG_HINT".into(), "QV11S0".into()), ("WU_TITLE".into(), "QV12S0".into()), ("WU_UPLOAD".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workshop_upload().on_choose(move || said.set("choose".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workshop_upload().on_choose(move || said.set("choose".into())))))
}

#[test]
fn workshop_upload_overrides_copy() {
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
