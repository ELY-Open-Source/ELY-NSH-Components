//! 1846 TextMessage: generated from compose; renders and answers its checks.

use ely_nsh_social::{TextMessageVariant, text_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_message().text("Running ten minutes late.").time("09:20").on_copy(move || said.set("copied".into())))))
}

#[test]
fn text_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Copy message").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:copied").unwrap(), "missing {}; on screen: {:?}", "text:said:copied", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_COPY".into(), "QV0S0".into()), ("TM_LESS".into(), "QV1S0".into()), ("TM_MORE".into(), "QV2S0".into()), ("TM_STATUSES".into(), "QV3S0 | QV3S1 | QV3S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_message().status(2u32).variant(TextMessageVariant::Outgoing).text("Running ten minutes late.").time("09:20").on_copy(move || said.set("copied".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_message().status(2u32).variant(TextMessageVariant::Outgoing).text("Running ten minutes late.").time("09:20").on_copy(move || said.set("copied".into())))))
}

#[test]
fn text_message_overrides_copy() {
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
