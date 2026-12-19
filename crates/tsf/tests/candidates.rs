//! Paging of the candidate window (the same as fcitx5's: 9 rows, the page of
//! the selected candidate).

use fluentim_tsf::candidates::{CandidateView, PAGE_SIZE};

fn view(n: usize, cursor: usize) -> CandidateView {
    CandidateView { items: (0..n).map(|i| format!("c{i}")).collect(), cursor, range: "よみ".into() }
}

#[test]
fn one_page() {
    let v = view(3, 2);
    assert_eq!(PAGE_SIZE, 9);
    assert_eq!(v.page(), 0);
    assert_eq!(v.page_count(), 1);
    assert_eq!(v.page_items(), 0..3);
    assert_eq!(v.page_starts(), vec![0]);
    assert_eq!(v.item_at_row(2), Some(2));
    assert_eq!(v.item_at_row(3), None);
    assert_eq!(v.header(), "よみ");
}

#[test]
fn the_page_of_the_cursor() {
    // 20 candidates: pages 0..9, 9..18, 18..20.
    for (cursor, page, items) in [(0, 0, 0..9), (8, 0, 0..9), (9, 1, 9..18), (17, 1, 9..18), (18, 2, 18..20), (19, 2, 18..20)] {
        let v = view(20, cursor);
        assert_eq!(v.page(), page, "cursor {cursor}");
        assert_eq!(v.page_items(), items, "cursor {cursor}");
    }
    let v = view(20, 19);
    assert_eq!(v.page_count(), 3);
    assert_eq!(v.page_starts(), vec![0, 9, 18]);
    assert_eq!(v.item_at_row(0), Some(18));
    assert_eq!(v.item_at_row(1), Some(19));
    assert_eq!(v.item_at_row(2), None);
    assert_eq!(v.header(), "よみ  3/3");
    // Exactly one full page.
    assert_eq!(view(9, 8).page_count(), 1);
    assert_eq!(view(10, 9).page_items(), 9..10);
}
