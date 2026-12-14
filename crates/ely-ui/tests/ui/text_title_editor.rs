//! 1417 TextTitleEditor: generated from compose; renders and answers its checks.

use ely_nsh_video::{text_title_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_title_editor().text("The Long Shore").fonts(vec!["Inter".into(), "Garamond".into()]).points(72.0).on_align(move |i: &u32| said.set(format!("align {i}").into())))))
}

#[test]
fn text_title_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:align 2").unwrap(), "missing {}; on screen: {:?}", "text:said:align 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TT_ALIGN".into(), "QV0S0".into()), ("TT_ALIGNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("TT_CHECKED".into(), "QV2S0 {item}".into()), ("TT_FONT".into(), "QV3S0".into()), ("TT_PICK".into(), "QV4S0".into()), ("TT_PLACEHOLDER".into(), "QV5S0".into()), ("TT_SIZE".into(), "QV6S0".into()), ("TT_TEXT".into(), "QV7S0".into()), ("TT_UNITS".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_title_editor().text("The Long Shore").fonts(vec!["Inter".into(), "Garamond".into()]).points(72.0).on_align(move |i: &u32| said.set(format!("align {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_title_editor().text("The Long Shore").fonts(vec!["Inter".into(), "Garamond".into()]).points(72.0).on_align(move |i: &u32| said.set(format!("align {i}").into())))))
}

#[test]
fn text_title_editor_overrides_copy() {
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
