//! Machine-readable codes as module runs: Code 128 (set B) bars and QR matrices; each error names the value.

use barcoders::sym::code128::Code128;
use qrcode::{Color, QrCode};

/// Dark runs `(start, length)` of one row of modules.
pub fn runs(row: impl IntoIterator<Item = bool>) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    let mut n = 0;
    for (i, dark) in row.into_iter().enumerate() {
        match (dark, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push((s, i - s));
                start = None;
            }
            _ => {}
        }
        n = i + 1;
    }
    if let Some(s) = start {
        out.push((s, n - s));
    }
    out
}

/// The bars of `value` in Code 128 set B: printable ASCII only.
pub fn code128(value: &str) -> Result<Vec<bool>, String> {
    if value.is_empty() || !value.chars().all(|c| (' '..='~').contains(&c)) {
        return Err(format!("{value:?} is not printable ASCII for Code 128"));
    }
    let code = Code128::new(format!("\u{0181}{value}"))
        .map_err(|e| format!("{value:?} cannot be a Code 128 barcode: {e:?}"))?;
    Ok(code.encode().into_iter().map(|m| m == 1).collect())
}

/// The modules of `value` as a QR code, row by row, with its width.
pub fn qr(value: &str) -> Result<(usize, Vec<bool>), String> {
    if value.is_empty() {
        return Err("an empty value is no QR code".to_owned());
    }
    let code =
        QrCode::new(value.as_bytes()).map_err(|e| format!("{value:?} cannot be a QR code: {e}"))?;
    Ok((
        code.width(),
        code.to_colors()
            .into_iter()
            .map(|c| c == Color::Dark)
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_join_neighbours() {
        assert_eq!(runs([true, true, false, true]), vec![(0, 2), (3, 1)]);
        assert_eq!(runs([false, false]), vec![]);
    }

    #[test]
    fn code128_starts_and_stops_with_bars_and_refuses_other_text() {
        let bars = code128("TR-0042").unwrap();
        assert!(bars[0] && *bars.last().unwrap());
        assert_eq!(bars.len() % 11, 2);
        assert!(code128("é").is_err());
        assert!(code128("").is_err());
    }

    #[test]
    fn qr_is_square_with_finder_corners() {
        let (w, m) = qr("https://example.com/s/42").unwrap();
        assert_eq!(m.len(), w * w);
        assert!(m[0] && m[w - 1] && m[(w - 1) * w]);
        assert!(qr("").is_err());
    }
}
