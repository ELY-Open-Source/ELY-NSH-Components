//! 2499 LostAndFound: generated from compose; renders and answers its checks.

use ely_nsh_gov::{lost_and_found};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lost_and_found().photos(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Black wallet, Line 2".into()]).on_report(move || said.set("report".into())))))
}

#[test]
fn lost_and_found_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Black wallet, Line 2$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Black wallet, Line 2$/i", app.screen().texts());
    app.press("text:REPORT LOST ITEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report").unwrap(), "missing {}; on screen: {:?}", "text:said:report", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LF_CLEAR".into(), "QV0S0".into()), ("LF_FOUND".into(), "QV1S0".into()), ("LF_GALLERY".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("LF_GO".into(), "QV3S0".into()), ("LF_HINT".into(), "QV4S0".into()), ("LF_RECENT".into(), "QV5S0".into()), ("LF_REPORT".into(), "QV6S0".into()), ("LF_SCOPE".into(), "QV7S0".into()), ("LF_SCOPES".into(), "QV8S0 | QV8S1 | QV8S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lost_and_found().photos(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Black wallet, Line 2".into()]).on_report(move || said.set("report".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lost_and_found().photos(vec!["asset:/gallery/assets/take1.png".into()]).captions(vec!["Black wallet, Line 2".into()]).on_report(move || said.set("report".into())))))
}

#[test]
fn lost_and_found_overrides_copy() {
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
