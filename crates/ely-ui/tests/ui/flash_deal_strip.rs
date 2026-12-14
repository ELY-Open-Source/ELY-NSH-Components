//! 0682 FlashDealStrip: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{flash_deal_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_deal_strip().deals(vec!["LAMPS -30%".into()]).on_open(move |i: &u32| said.set(format!("deal {i}").into()))))
}

#[test]
fn flash_deal_strip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOP DEALS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deal 0").unwrap(), "missing {}; on screen: {:?}", "text:said:deal 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FD_ENDS".into(), "QV0S0".into()), ("FD_LABEL".into(), "QV1S0".into()), ("FD_OPEN".into(), "QV2S0".into()), ("FD_OVER".into(), "QV3S0".into()), ("FD_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_deal_strip().deals(vec!["LAMPS -30%".into()]).on_open(move |i: &u32| said.set(format!("deal {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_deal_strip().deals(vec!["LAMPS -30%".into()]).on_open(move |i: &u32| said.set(format!("deal {i}").into()))))
}

#[test]
fn flash_deal_strip_overrides_copy() {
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
