//! 0593 VariantSelector: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{VariantSelectorEvent, variant_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_selector().colors(vec!["SAND".into(), "INK".into()]).sizes(vec!["S".into(), "M".into(), "L".into()]).soldout(vec!["S".into()]).on_change(move |e: &VariantSelectorEvent| { let VariantSelectorEvent::Change(c, s) = e; said.set(format!("pick {c} {s}").into()) })))
}

#[test]
fn variant_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VS_COLOR".into(), "QV0S0".into()), ("VS_PICK".into(), "QV1S0".into()), ("VS_PICKED".into(), "QV2S0 {color} {size}".into()), ("VS_SIZE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_selector().colors(vec!["SAND".into(), "INK".into()]).sizes(vec!["S".into(), "M".into(), "L".into()]).soldout(vec!["S".into()]).on_change(move |e: &VariantSelectorEvent| { let VariantSelectorEvent::Change(c, s) = e; said.set(format!("pick {c} {s}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_selector().colors(vec!["SAND".into(), "INK".into()]).sizes(vec!["S".into(), "M".into(), "L".into()]).soldout(vec!["S".into()]).on_change(move |e: &VariantSelectorEvent| { let VariantSelectorEvent::Change(c, s) = e; said.set(format!("pick {c} {s}").into()) })))
}

#[test]
fn variant_selector_overrides_copy() {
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
