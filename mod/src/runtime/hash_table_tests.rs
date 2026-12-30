//! The tables of the maps that are no `HashMap`, against `hash_table_sequences_java25.txt`:
//! random maps built, changed and walked by JDK 25.

use super::*;

const SEQUENCES: &str = crate::runtime::vendored_hash_table_sequences_java25_txt::VENDORED_DATA;

struct Replay {
    layout: Layout,
    table: HashTable,
    hashes: HashMap<String, i32>,
}

impl Replay {
    fn put(&mut self, key: &str, hash: i32) {
        self.hashes.insert(key.into(), hash);
        let key = Value::Ref(Some(key.into()));
        if !self.table.contains(&collection_item_marker(&key)) {
            self.table.insert(&key, Some(hash)).unwrap();
        }
    }

    fn put_all(&mut self, entries: &[(String, i32)]) {
        self.table.presize(entries.len()).unwrap();
        for (key, hash) in entries {
            self.put(key, *hash);
        }
    }

    fn keys(&self) -> Vec<String> {
        self.table
            .keys()
            .into_iter()
            .map(|key| match key {
                Value::Ref(Some(text)) => text,
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn copy(&mut self) {
        let entries: Vec<(String, i32)> = self
            .keys()
            .into_iter()
            .map(|key| {
                let hash = self.hashes[&key];
                (key, hash)
            })
            .collect();
        self.table = HashTable::for_copy(self.layout, entries.len());
        self.put_all(&entries);
    }
}

fn entry(text: &str) -> (String, i32) {
    let (key, hash) = text.split_once(':').unwrap();
    (key.into(), hash.parse().unwrap())
}

fn made(class: &str, how: &str) -> Replay {
    let layout = match class {
        "ht" => Layout::Hashtable,
        "weak" => Layout::Weak,
        _ => Layout::Concurrent,
    };
    let parts: Vec<&str> = how.split(':').collect();
    let capacity = parts.get(1).map(|text| text.parse::<i32>().unwrap());
    let writers = parts.get(3).map(|text| text.parse::<i32>().unwrap());
    let load = parts.get(2).map_or(0.75, |text| text.parse().unwrap());
    let capacity = match class {
        "props" => capacity.or(Some(8)),
        _ => capacity.map(|capacity| capacity.max(writers.unwrap_or(0))),
    };
    Replay {
        layout,
        table: HashTable::laid_out(layout, capacity, load),
        hashes: HashMap::new(),
    }
}

#[test]
fn every_table_is_walked_as_jdk_25_walks_it() {
    let (mut checked, mut trees, mut wrong) = (0, 0, Vec::new());
    for line in SEQUENCES.lines() {
        let mut parts = line.split(' ');
        let (class, how, steps, java) = (
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap(),
            parts.next().unwrap().trim_start_matches('='),
        );
        let mut replay = made(class, how);
        for step in steps.split(',').filter(|step| !step.is_empty()) {
            let (kind, rest) = step.split_at(1);
            match kind {
                "-" => {
                    let key = Value::Ref(Some(rest.into()));
                    replay.table.remove(&collection_item_marker(&key));
                }
                "x" => replay.table.clear(),
                "P" => {
                    let entries: Vec<_> = rest
                        .split(';')
                        .filter(|text| !text.is_empty())
                        .map(entry)
                        .collect();
                    replay.put_all(&entries);
                }
                "C" => replay.copy(),
                "L" if class == "props" => replay.copy(),
                "L" => {}
                _ => {
                    let (key, hash) = entry(rest);
                    replay.put(&key, hash);
                }
            }
        }
        if replay.table.treeified {
            trees += 1;
            continue;
        }
        checked += 1;
        let keys = replay.keys();
        for (rank, key) in keys.iter().enumerate() {
            let marker = collection_item_marker(&Value::Ref(Some(key.clone())));
            assert_eq!(replay.table.rank_of(&marker), Some(rank), "{line}");
        }
        let java: Vec<&str> = java.split(',').filter(|key| !key.is_empty()).collect();
        if keys != java {
            wrong.push(format!("{line}\n  got {}", keys.join(",")));
        }
    }
    assert!(wrong.is_empty(), "{}: {}", wrong.len(), wrong[0]);
    assert_eq!((checked + trees, trees), (640, 0));
}
