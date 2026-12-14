//! 0644 OrderPlacedConfirmation: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{order_placed_confirmation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_placed_confirmation().order("NS-20418").email("ana@nord.example").arrives("APR 14").on_track(move || said.set("track".into()))))
}

#[test]
fn order_placed_confirmation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NS-20418").unwrap(), "missing {}; on screen: {:?}", "text:NS-20418", app.screen().texts());
    app.press("text:TRACK ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:track").unwrap(), "missing {}; on screen: {:?}", "text:said:track", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OP_ARRIVES".into(), "QV0S0 {when}".into()), ("OP_CONTINUE".into(), "QV1S0".into()), ("OP_COPY".into(), "QV2S0".into()), ("OP_DONE".into(), "QV3S0".into()), ("OP_NUMBER".into(), "QV4S0".into()), ("OP_RECEIPT".into(), "QV5S0 {email}".into()), ("OP_TITLE".into(), "QV6S0".into()), ("OP_TRACK".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_placed_confirmation().order("NS-20418").email("ana@nord.example").arrives("APR 14").on_track(move || said.set("track".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_placed_confirmation().order("NS-20418").email("ana@nord.example").arrives("APR 14").on_track(move || said.set("track".into()))))
}

#[test]
fn order_placed_confirmation_overrides_copy() {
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
