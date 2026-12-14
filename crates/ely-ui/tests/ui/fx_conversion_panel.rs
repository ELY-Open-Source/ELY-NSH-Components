//! 0510 FxConversionPanel: generated from compose; renders and answers its checks.

use ely_nsh_banking::{fx_conversion_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(fx_conversion_panel().currencies(vec!["USD".into(), "EUR".into()]).rates(vec![1.0, 0.5]))))
}

#[test]
fn fx_conversion_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:You receive 50.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:You receive 50.00 EUR", app.screen().texts());
    app.press("label:Swap currencies").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:You receive 200.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:You receive 200.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FX_AMOUNT".into(), "QV0S0".into()), ("FX_CONVERT".into(), "QV1S0".into()), ("FX_FROM".into(), "QV2S0".into()), ("FX_GET".into(), "QV3S0".into()), ("FX_RATE".into(), "QV4S0".into()), ("FX_SWAP".into(), "QV5S0".into()), ("FX_TITLE".into(), "QV6S0".into()), ("FX_TO".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(fx_conversion_panel().currencies(vec!["USD".into(), "EUR".into()]).rates(vec![1.0, 0.5]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(fx_conversion_panel().currencies(vec!["USD".into(), "EUR".into()]).rates(vec![1.0, 0.5]))))
}

#[test]
fn fx_conversion_panel_overrides_copy() {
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
