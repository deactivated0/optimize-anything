#[path = "catalog.rs"]
mod catalog;

use catalog::{catalog, lookup_all};

#[test]
fn preserves_first_price_for_duplicate_ids() {
    assert_eq!(
        lookup_all(&[(7, 20), (7, 30), (4, 99)], &[7, 4, 7]),
        vec![Some(20), Some(99), Some(20)]
    );
}

#[test]
fn distinguishes_zero_and_missing() {
    assert_eq!(
        lookup_all(&[(4, 0)], &[0, 4, u32::MAX, 4]),
        vec![None, Some(0), None, Some(0)]
    );
}

#[test]
fn handles_empty_inputs() {
    assert_eq!(lookup_all(&[], &[]), vec![]);
    assert_eq!(lookup_all(&[], &[0, 3]), vec![None, None]);
    assert_eq!(lookup_all(&[(3, 4)], &[]), vec![]);
}

#[test]
fn matches_reference_on_seeded_catalog() {
    let (rows, queries) = catalog(905, 2_001);
    let expected: Vec<_> = queries
        .iter()
        .map(|key| rows.iter().find(|row| row.0 == *key).map(|row| row.1))
        .collect();
    assert_eq!(lookup_all(&rows, &queries), expected);
}

#[test]
fn keeps_order_and_duplicate_queries() {
    let rows = [(3, 9), (6, 3), (u32::MAX, 31), (0, 90)];
    let queries = [6, 0, u32::MAX, 4, 3, 0, 6];
    assert_eq!(
        lookup_all(&rows, &queries),
        vec![Some(3), Some(90), Some(31), None, Some(9), Some(90), Some(3)]
    );
}
