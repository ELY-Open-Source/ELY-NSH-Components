//! 0517 VirtualCardGenerator: generated from compose; renders and answers its checks.

use ely_nsh_banking::{virtual_card_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(virtual_card_generator().variant(ely_nsh_banking::VirtualCardGeneratorVariant::List).on_generate(move |e: &ely_nsh_banking::VirtualCardGeneratorEvent| { let ely_nsh_banking::VirtualCardGeneratorEvent::Generate(k, c, _) = e; said.set(format!("make {k} {c:.0}").into()) }))))
}

#[test]
fn virtual_card_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ISSUE VIRTUAL CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:make 0 100").unwrap(), "missing {}; on screen: {:?}", "text:said:make 0 100", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VG_CAP".into(), "QV0S0".into()), ("VG_EXPIRY".into(), "QV1S0".into()), ("VG_KEYS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("VG_KIND".into(), "QV3S0".into()), ("VG_KINDS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("VG_KIND_HINTS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("VG_MADE".into(), "QV6S0".into()), ("VG_MADE_BODY".into(), "QV7S0".into()), ("VG_MAKE".into(), "QV8S0".into()), ("VG_MONTHS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6 | QV9S7 | QV9S8 | QV9S9 | QV9S10 | QV9S11".into()), ("VG_WEEKDAYS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3 | QV10S4 | QV10S5 | QV10S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(virtual_card_generator().variant(ely_nsh_banking::VirtualCardGeneratorVariant::List).on_generate(move |e: &ely_nsh_banking::VirtualCardGeneratorEvent| { let ely_nsh_banking::VirtualCardGeneratorEvent::Generate(k, c, _) = e; said.set(format!("make {k} {c:.0}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(virtual_card_generator().variant(ely_nsh_banking::VirtualCardGeneratorVariant::List).on_generate(move |e: &ely_nsh_banking::VirtualCardGeneratorEvent| { let ely_nsh_banking::VirtualCardGeneratorEvent::Generate(k, c, _) = e; said.set(format!("make {k} {c:.0}").into()) }))))
}

#[test]
fn virtual_card_generator_overrides_copy() {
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
