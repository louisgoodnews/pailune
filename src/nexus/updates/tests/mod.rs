use super::*;

fn step(old: u64, new: u64) -> FileUpdate {
    FileUpdate {
        old_file_id: old,
        new_file_id: new,
        new_file_name: format!("f{new}"),
    }
}

#[test]
fn follows_the_chain_to_its_end() {
    let chain = [step(1, 2), step(2, 5), step(9, 10)];
    assert_eq!(latest_successor(&chain, 1), Some(5));
    assert_eq!(latest_successor(&chain, 5), None);
    assert_eq!(latest_successor(&chain, 7), None);
    // A (broken) cyclic chain terminates instead of looping forever.
    assert!(latest_successor(&[step(1, 2), step(2, 1)], 1).is_some());
    let list = FileList {
        files: vec![],
        file_updates: chain.to_vec(),
    };
    assert_eq!(describe(&list, 5), "f5");
}
