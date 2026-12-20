use fluentim_tsf::mode::{letter, tint, tooltip};

#[test]
fn letters_and_tooltips() {
    assert_eq!(letter(true), "あ");
    assert_eq!(letter(false), "A");
    assert!(tooltip(true).contains("ひらがな"));
    assert!(tooltip(false).contains("直接入力"));
}

#[test]
fn tint_takes_coverage_as_alpha() {
    // Black background, white text, a grey edge and a ClearType-coloured edge.
    let mut px = [0x000000, 0xffffff, 0x808080, 0x00ff00];
    tint(&mut px, 0xffffff);
    assert_eq!(px, [0x00000000, 0xffffffff, 0x80808080, 0xffffffff]);

    let mut px = [0x000000, 0xffffff, 0x808080];
    tint(&mut px, 0x000000);
    assert_eq!(px, [0x00000000, 0xff000000, 0x80000000]);

    // Premultiplied: no channel exceeds alpha.
    let mut px = [0x404040];
    tint(&mut px, 0xff8000);
    assert_eq!(px, [0x40402000]);
}
