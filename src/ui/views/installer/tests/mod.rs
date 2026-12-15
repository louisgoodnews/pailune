use super::*;

#[test]
fn group_rules_hold_when_clicking() {
    let picks = vec![(0, 0, 1), (0, 1, 0)];
    assert_eq!(
        toggled(&picks, (0, 0, 0), GroupKind::ExactlyOne),
        [(0, 1, 0), (0, 0, 0)]
    );
    assert_eq!(
        toggled(&picks, (0, 0, 1), GroupKind::AtMostOne),
        [(0, 1, 0)]
    );
    assert_eq!(
        toggled(&picks, (0, 0, 1), GroupKind::AtLeastOne),
        picks.iter().rev().copied().collect::<Vec<_>>()
    );
    assert_eq!(
        toggled(&picks, (0, 1, 1), GroupKind::Any),
        [(0, 0, 1), (0, 1, 0), (0, 1, 1)]
    );
}
