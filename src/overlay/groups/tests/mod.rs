use super::*;

#[test]
fn tables_get_groups_of_their_own() {
    let file = |vpath: &str| Packed {
        vpath: vpath.into(),
        stored: vec![1],
        orig_size: 1,
        flags: 0,
    };
    let sets = split(vec![
        file("gamedata/binarystaticinfo__/bin/iteminfo.staticinfobody"),
        file("ui/a.css"),
        file("gamedata/binarystaticinfo__/bin/dropsetinfo.staticinfoheader"),
        file("gamedata/binarystaticinfo__/bin/iteminfo.staticinfoheader"),
        file("gamedata/binarystaticinfo__/bin/dropsetinfo.staticinfobody"),
    ]);
    let names: Vec<Vec<&str>> = sets
        .iter()
        .map(|s| {
            s.iter()
                .map(|p| p.vpath.rsplit('/').next().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(
        names,
        [
            vec!["a.css"],
            vec!["dropsetinfo.staticinfoheader", "dropsetinfo.staticinfobody"],
            vec!["iteminfo.staticinfobody", "iteminfo.staticinfoheader"],
        ]
    );
    assert!(
        split(vec![file("gamedata/x/y.pabgb")]).len() == 1,
        "no empty main group"
    );
}
