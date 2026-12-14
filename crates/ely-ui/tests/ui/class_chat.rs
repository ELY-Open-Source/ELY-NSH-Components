//! 0958 ClassChat: generated from compose; renders and answers its checks.

use ely_nsh_education::{class_chat};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_chat().authors(vec!["Ms Lund".into()]).messages(vec!["Open page 42.".into()]).times(vec!["09:02".into()]).me("Omar").on_channel(move |i: &u32| said.set(format!("channel {i}").into()))))
}

#[test]
fn class_chat_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Open page 42.").unwrap(), "missing {}; on screen: {:?}", "text:Open page 42.", app.screen().texts());
    app.press("text:TEACHER ONLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:channel 1").unwrap(), "missing {}; on screen: {:?}", "text:said:channel 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CH_CHANNEL".into(), "QV0S0".into()), ("CH_CHANNELS".into(), "QV1S0 | QV1S1".into()), ("CH_COMPOSER".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n} {max} | QV2S4".into()), ("CH_LABEL".into(), "QV3S0".into()), ("CH_PLACEHOLDER".into(), "QV4S0".into()), ("CH_THREAD".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5".into()), ("CH_TO_ALL".into(), "QV6S0".into()), ("CH_TO_TEACHER".into(), "QV7S0".into()), ("CH_TYPING".into(), "QV8S0 {name} | QV8S1 {a} {b} | QV8S2 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_chat().authors(vec!["Ms Lund".into()]).messages(vec!["Open page 42.".into()]).times(vec!["09:02".into()]).me("Omar").on_channel(move |i: &u32| said.set(format!("channel {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_chat().authors(vec!["Ms Lund".into()]).messages(vec!["Open page 42.".into()]).times(vec!["09:02".into()]).me("Omar").on_channel(move |i: &u32| said.set(format!("channel {i}").into()))))
}

#[test]
fn class_chat_overrides_copy() {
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
