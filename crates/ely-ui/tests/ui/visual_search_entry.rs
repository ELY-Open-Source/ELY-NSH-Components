//! 0620 VisualSearchEntry: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{visual_search_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_search_entry().on_upload(move || said.set("upload".into()))))
}

#[test]
fn visual_search_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VISUAL SEARCH").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:UPLOAD PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upload").unwrap(), "missing {}; on screen: {:?}", "text:said:upload", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VE_CAMERA".into(), "QV0S0".into()), ("VE_CLOSE".into(), "QV1S0".into()), ("VE_CONTROLS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6".into()), ("VE_HOW".into(), "QV3S0".into()), ("VE_OPEN".into(), "QV4S0".into()), ("VE_TITLE".into(), "QV5S0".into()), ("VE_UPLOAD".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_search_entry().on_upload(move || said.set("upload".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visual_search_entry().on_upload(move || said.set("upload".into()))))
}

#[test]
fn visual_search_entry_overrides_copy() {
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
