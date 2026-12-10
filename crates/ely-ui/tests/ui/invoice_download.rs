//! 0655 InvoiceDownload: generated from compose; renders and answers its checks.

use ely_commerce::{invoice_download};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_download().files(vec!["INV-1.PDF".into()]).sizes(vec![42000.0]).dates(vec!["APR 2".into()])))
}

#[test]
fn invoice_download_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INV-1.PDF").unwrap(), "missing {}; on screen: {:?}", "text:INV-1.PDF", app.screen().texts());
}
