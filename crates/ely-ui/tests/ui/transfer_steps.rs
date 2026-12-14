//! 1754 TransferSteps: generated from compose; renders and answers its checks.

use ely_nsh_travel::{transfer_steps};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transfer_steps().steps(vec!["Walk to Mill Lane".into()]))))
}

#[test]
fn transfer_steps_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/walk to mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/walk to mill lane/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_DONE".into(), "QV0S0 {step}".into()), ("TX_FIGURES".into(), "QV1S0".into()), ("TX_ITEMS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("TX_LABEL".into(), "QV3S0".into()), ("TX_STEP".into(), "QV4S0 {n} {total} {step}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transfer_steps().steps(vec!["Walk to Mill Lane".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transfer_steps().steps(vec!["Walk to Mill Lane".into()]))))
}

#[test]
fn transfer_steps_overrides_copy() {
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
