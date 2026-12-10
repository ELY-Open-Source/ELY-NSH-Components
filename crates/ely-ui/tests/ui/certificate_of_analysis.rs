//! 2255 CertificateOfAnalysis: generated from compose; renders and answers its checks.

use ely_industry::{certificate_of_analysis};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(certificate_of_analysis().product("Resin R-40").lot("L-0420").rows(vec![vec!["Viscosity".into(), "ASTM D2196".into(), "800-1200".into(), "1010".into()]]).code("https://coa.example/L-0420").on_download(move || said.set("download".into())))))
}

#[test]
fn certificate_of_analysis_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1010").unwrap(), "missing {}; on screen: {:?}", "text:1010", app.screen().texts());
    app.press("text:DOWNLOAD COA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}
