//! 2527 ChatTranscript: generated from compose; renders and answers its checks.

use ely_nsh_ai::{chat_transcript};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_transcript().title("Trip plan").authors(vec!["You".into(), "Agent".into()]).messages(vec!["Find trains".into(), "Three options found".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").typing(vec!["Agent".into()]))))
}

#[test]
fn chat_transcript_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Three options found").unwrap(), "missing {}; on screen: {:?}", "text:Three options found", app.screen().texts());
    assert!(app.screen().matches("text:/Trip plan/i").unwrap(), "missing {}; on screen: {:?}", "text:/Trip plan/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_COUNT".into(), "QV0S0 {n}".into()), ("CR_THREAD".into(), "QV1S0".into()), ("CR_TYPING".into(), "QV2S0 {name} | QV2S1 {a} {b} | QV2S2 {n}".into()), ("CR_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_transcript().title("Trip plan").authors(vec!["You".into(), "Agent".into()]).messages(vec!["Find trains".into(), "Three options found".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").typing(vec!["Agent".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_transcript().title("Trip plan").authors(vec!["You".into(), "Agent".into()]).messages(vec!["Find trains".into(), "Three options found".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").typing(vec!["Agent".into()]))))
}

#[test]
fn chat_transcript_overrides_copy() {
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
