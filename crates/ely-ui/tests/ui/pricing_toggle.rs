//! 2050 PricingToggle: generated from compose; renders and answers its checks.

use ely_nsh_media::{pricing_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pricing_toggle().monthly(10.0).yearly(96.0).currency("USD").on_change(move |i: &u32| said.set(format!("bill {i}").into())))))
}

#[test]
fn pricing_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:YEARLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bill 1").unwrap(), "missing {}; on screen: {:?}", "text:said:bill 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PT_LABEL".into(), "QV0S0".into()), ("PT_OPTIONS".into(), "QV1S0 | QV1S1".into()), ("PT_PER".into(), "QV2S0 | QV2S1".into()), ("PT_SAVE".into(), "QV3S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pricing_toggle().monthly(10.0).yearly(96.0).currency("USD").on_change(move |i: &u32| said.set(format!("bill {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pricing_toggle().monthly(10.0).yearly(96.0).currency("USD").on_change(move |i: &u32| said.set(format!("bill {i}").into())))))
}

#[test]
fn pricing_toggle_overrides_copy() {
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
