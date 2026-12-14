//! 0546 PosTerminalScreen: generated from compose; renders and answers its checks.

use ely_nsh_banking::{pos_terminal_screen};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(pos_terminal_screen().serial(4821).currency("USD").on_charge(move |v: &f64| said.set(format!("charge {v:.2}").into())))))
}

#[test]
fn pos_terminal_screen_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:2").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:OK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:charge 1.25").unwrap(), "missing {}; on screen: {:?}", "text:said:charge 1.25", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("POS_BACKLIGHT".into(), "QV0S0".into()), ("POS_CLEAR".into(), "QV1S0".into()), ("POS_KEY".into(), "QV2S0".into()), ("POS_LABEL".into(), "QV3S0".into()), ("POS_LAMP".into(), "QV4S0 {n}".into()), ("POS_LAMP_OFF".into(), "QV5S0".into()), ("POS_LAMP_ON".into(), "QV6S0".into()), ("POS_LEGENDS".into(), "QV7S0 | QV7S1 {n} | QV7S2 | QV7S3".into()), ("POS_OK".into(), "QV8S0".into()), ("POS_SCREEN".into(), "QV9S0".into()), ("POS_TAP".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(pos_terminal_screen().serial(4821).currency("USD").on_charge(move |v: &f64| said.set(format!("charge {v:.2}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(pos_terminal_screen().serial(4821).currency("USD").on_charge(move |v: &f64| said.set(format!("charge {v:.2}").into())))))
}

#[test]
fn pos_terminal_screen_overrides_copy() {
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
