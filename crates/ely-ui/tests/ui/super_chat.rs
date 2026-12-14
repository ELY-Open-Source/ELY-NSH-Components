//! 2036 SuperChat: generated from compose; renders and answers its checks.

use ely_nsh_media::{super_chat};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(super_chat().sender("Ana").amount("$20").message("Great set").on_thank(move || said.set("thank".into())))))
}

#[test]
fn super_chat_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:THANK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:thank").unwrap(), "missing {}; on screen: {:?}", "text:said:thank", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_ANNOUNCE".into(), "QV0S0 {amount} {name}".into()), ("SX_PINNED".into(), "QV1S0".into()), ("SX_THANK".into(), "QV2S0".into()), ("SX_TIERS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(super_chat().sender("Ana").amount("$20").message("Great set").on_thank(move || said.set("thank".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(super_chat().sender("Ana").amount("$20").message("Great set").on_thank(move || said.set("thank".into())))))
}

#[test]
fn super_chat_overrides_copy() {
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
