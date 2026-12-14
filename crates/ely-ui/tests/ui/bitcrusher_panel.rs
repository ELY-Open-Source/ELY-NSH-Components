//! 1360 BitcrusherPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{bitcrusher_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bitcrusher_panel().bits(8.0).rate(12.0).mix(0.5))))
}

#[test]
fn bitcrusher_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/8-12/").unwrap(), "missing {}; on screen: {:?}", "label:/8-12/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BC_BITS".into(), "QV0S0".into()), ("BC_BITS_VALUE".into(), "QV1S0 {value}".into()), ("BC_FIGURE".into(), "QV2S0".into()), ("BC_KHZ".into(), "QV3S0 {value}".into()), ("BC_MIX".into(), "QV4S0".into()), ("BC_RATE".into(), "QV5S0".into()), ("BC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bitcrusher_panel().bits(8.0).rate(12.0).mix(0.5))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bitcrusher_panel().bits(8.0).rate(12.0).mix(0.5))))
}

#[test]
fn bitcrusher_panel_overrides_copy() {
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
