//! 2570 DocumentChunkView: generated from compose; renders and answers its checks.

use ely_nsh_ai::{document_chunk_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_chunk_view().document("Handbook.pdf").chunks(vec!["Leave starts".into(), "Refunds take 5 days".into()]).tokens(vec![120, 96]).query("refund").on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn document_chunk_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Leave starts").unwrap(), "missing {}; on screen: {:?}", "text:Leave starts", app.screen().texts());
    app.press("text:02").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:page 2").unwrap(), "missing {}; on screen: {:?}", "text:said:page 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DC_COUNT".into(), "QV0S0 {n}".into()), ("DC_ELLIPSIS".into(), "QV1S0".into()), ("DC_NEXT".into(), "QV2S0".into()), ("DC_PAGE".into(), "QV3S0 {n}".into()), ("DC_PAGES".into(), "QV4S0".into()), ("DC_PREVIOUS".into(), "QV5S0".into()), ("DC_TOKENS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_chunk_view().document("Handbook.pdf").chunks(vec!["Leave starts".into(), "Refunds take 5 days".into()]).tokens(vec![120, 96]).query("refund").on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_chunk_view().document("Handbook.pdf").chunks(vec!["Leave starts".into(), "Refunds take 5 days".into()]).tokens(vec![120, 96]).query("refund").on_page(move |p: &u32| said.set(format!("page {p}").into())))))
}

#[test]
fn document_chunk_view_overrides_copy() {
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
