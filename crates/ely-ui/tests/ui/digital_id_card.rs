//! 2421 DigitalIdCard: generated from compose; renders and answers its checks.

use ely_nsh_gov::{digital_id_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(digital_id_card().name("Lin Qiao").kind("Resident card").details(vec!["440106 1990 0312".into()]).code("ID:440106").on_show(move || said.set("show".into())))))
}

#[test]
fn digital_id_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^440106 1990 0312$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^440106 1990 0312$/i", app.screen().texts());
    app.press("text:SHOW FULL CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show").unwrap(), "missing {}; on screen: {:?}", "text:said:show", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DI_CODE".into(), "QV0S0".into()), ("DI_DETAILS".into(), "QV1S0".into()), ("DI_NO_PHOTO".into(), "QV2S0".into()), ("DI_PHOTO".into(), "QV3S0".into()), ("DI_SCAN".into(), "QV4S0".into()), ("DI_SHOW".into(), "QV5S0".into()), ("DI_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(digital_id_card().name("Lin Qiao").kind("Resident card").details(vec!["440106 1990 0312".into()]).code("ID:440106").on_show(move || said.set("show".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(digital_id_card().name("Lin Qiao").kind("Resident card").details(vec!["440106 1990 0312".into()]).code("ID:440106").on_show(move || said.set("show".into())))))
}

#[test]
fn digital_id_card_overrides_copy() {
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
