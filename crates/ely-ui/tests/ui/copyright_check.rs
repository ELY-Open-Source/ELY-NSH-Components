//! 2030 CopyrightCheck: generated from compose; renders and answers its checks.

use ely_nsh_media::{copyright_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(copyright_check().scanned(1.0).claims(vec!["Tide song".into()]).owners(vec!["Wave Rec".into()]).spans(vec!["0:10-0:40".into()]).on_dispute(move |i: &u32| said.set(format!("dispute {i}").into())))))
}

#[test]
fn copyright_check_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DISPUTE CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute 0").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_CLAIM".into(), "QV0S0 {owner} {span}".into()), ("CK_CLEAR".into(), "QV1S0".into()), ("CK_CLEAR_BODY".into(), "QV2S0".into()), ("CK_DISPUTE".into(), "QV3S0".into()), ("CK_FORMAT".into(), "QV4S0 {value}".into()), ("CK_SCAN".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(copyright_check().scanned(1.0).claims(vec!["Tide song".into()]).owners(vec!["Wave Rec".into()]).spans(vec!["0:10-0:40".into()]).on_dispute(move |i: &u32| said.set(format!("dispute {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(copyright_check().scanned(1.0).claims(vec!["Tide song".into()]).owners(vec!["Wave Rec".into()]).spans(vec!["0:10-0:40".into()]).on_dispute(move |i: &u32| said.set(format!("dispute {i}").into())))))
}

#[test]
fn copyright_check_overrides_copy() {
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
