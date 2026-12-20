//! What the input mode indicator (the "あ" or "A" in the taskbar) shows, and
//! how its icon is made from drawn text.
//!
//! The icon is drawn at run time, not loaded from a resource: GDI draws the
//! letter white on black into a 32-bit bitmap, and [`tint`] turns that into
//! one colour with the letter's coverage as alpha.

/// The letter the indicator shows: "あ" while fluentim takes Japanese input,
/// "A" while keys go to the application as they are.
pub fn letter(open: bool) -> &'static str {
    if open { "あ" } else { "A" }
}

/// The tooltip of the indicator.
pub fn tooltip(open: bool) -> &'static str {
    if open { "fluentim: ひらがな（クリックで直接入力）" } else { "fluentim: 直接入力（クリックでひらがな）" }
}

/// Turns pixels of white text drawn on black (0x00RRGGBB, as GDI writes a
/// 32-bit bitmap) into `rgb` (0xRRGGBB) with the text's coverage as alpha,
/// premultiplied, as an icon's 32-bit colour bitmap takes it.
pub fn tint(pixels: &mut [u32], rgb: u32) {
    let (r, g, b) = ((rgb >> 16) & 0xff, (rgb >> 8) & 0xff, rgb & 0xff);
    for p in pixels {
        // ClearType may colour the edges: the brightest channel is the coverage.
        let a = ((*p >> 16) & 0xff).max((*p >> 8) & 0xff).max(*p & 0xff);
        *p = (a << 24) | ((r * a / 255) << 16) | ((g * a / 255) << 8) | (b * a / 255);
    }
}
