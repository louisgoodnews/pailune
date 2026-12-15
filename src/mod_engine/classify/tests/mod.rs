use super::*;

#[test]
fn classifies_by_placement() {
    assert_eq!(classify([]), ModKind::Empty);
    assert_eq!(classify([Placement::Bin64, Placement::Skip]), ModKind::Asi);
    assert_eq!(classify([Placement::JsonPatch; 3]), ModKind::Json);
    assert_eq!(
        classify([Placement::PrebuiltGroup, Placement::Pack]),
        ModKind::Mixed
    );
}
