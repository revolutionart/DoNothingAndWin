//! Compact component sizes, so Engine options can open without reading the full
//! installation manifest, which lists every engine file and takes seconds to parse.
use crate::{
    buildpatch,
    installer::Plan,
    maintenance,
    model::{Installation, Snapshot},
    storage,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

const FORMAT: u32 = 1;

/// Identifies the installed files a summary describes. Any install, update, repair or
/// component change rewrites at least one of them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp(Vec<Option<(u128, u64)>>);
impl Stamp {
    pub fn read(engine: &Path) -> Self {
        Self(
            [
                maintenance::RECORD,
                "Engine/Build/Build.version",
                ".engine-workspace-install.json",
            ]
            .iter()
            .map(|name| {
                let data = std::fs::metadata(engine.join(name)).ok()?;
                let modified = data.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
                Some((modified.as_nanos(), data.len()))
            })
            .collect(),
        )
    }
}

/// Files with the same set of component tags. Untagged files are always installed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Group {
    tags: Vec<String>,
    bytes: u64,
}
/// Chunks used by the same file groups. A shared chunk is downloaded only once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Chunks {
    groups: Vec<usize>,
    bytes: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub tags: Vec<String>,
    pub selected: Vec<String>,
    groups: Vec<Group>,
    chunks: Vec<Chunks>,
}
impl Summary {
    pub fn new(plan: &Plan) -> Self {
        let mut indices: HashMap<&[String], usize> = HashMap::new();
        let mut groups: Vec<Group> = vec![];
        let mut users: HashMap<&str, Vec<usize>> = HashMap::new();
        for file in &plan.manifest.files {
            let index = *indices.entry(&file.tags).or_insert_with(|| {
                groups.push(Group {
                    tags: file.tags.clone(),
                    bytes: 0,
                });
                groups.len() - 1
            });
            groups[index].bytes += file.size();
            for part in &file.parts {
                let users = users.entry(&part.guid).or_default();
                if !users.contains(&index) {
                    users.push(index);
                }
            }
        }
        let mut shared: HashMap<Vec<usize>, u64> = HashMap::new();
        for (guid, mut users) in users {
            if let Some(chunk) = plan.manifest.chunks.get(guid) {
                users.sort_unstable();
                *shared.entry(users).or_default() += chunk.size;
            }
        }
        let mut chunks: Vec<_> = shared
            .into_iter()
            .map(|(groups, bytes)| Chunks { groups, bytes })
            .collect();
        chunks.sort_by(|a, b| a.groups.cmp(&b.groups));
        let tags: BTreeSet<_> = groups.iter().flat_map(|g| g.tags.clone()).collect();
        Self {
            tags: tags.into_iter().collect(),
            selected: plan.selected.clone(),
            groups,
            chunks,
        }
    }
    pub fn core_size(&self) -> u64 {
        self.groups
            .iter()
            .filter(|g| g.tags.is_empty())
            .map(|g| g.bytes)
            .sum()
    }
    pub fn size(&self, tag: &str) -> u64 {
        self.groups
            .iter()
            .filter(|g| g.tags.iter().any(|t| t == tag))
            .map(|g| g.bytes)
            .sum()
    }
    pub fn disk(&self, selected: &[String]) -> u64 {
        self.groups
            .iter()
            .filter(|g| wanted(g, selected))
            .map(|g| g.bytes)
            .sum()
    }
    /// Download for `selected`. `installed` is the current selection of an existing
    /// engine, or `None` for a new installation.
    pub fn download(&self, selected: &[String], installed: Option<&[String]>) -> u64 {
        let added = |index: &usize| {
            self.groups.get(*index).is_some_and(|g| {
                wanted(g, selected) && installed.is_none_or(|installed| !wanted(g, installed))
            })
        };
        self.chunks
            .iter()
            .filter(|c| c.groups.iter().any(added))
            .map(|c| c.bytes)
            .sum()
    }
}
fn wanted(group: &Group, selected: &[String]) -> bool {
    group.tags.is_empty() || group.tags.iter().any(|t| selected.contains(t))
}

#[derive(Serialize, Deserialize)]
struct Saved {
    format: u32,
    stamp: Stamp,
    summary: Summary,
}
fn location(directory: &Path, engine: &Path) -> PathBuf {
    let key = buildpatch::hex(&buildpatch::digest(
        engine.to_string_lossy().to_lowercase().as_bytes(),
    ));
    directory.join(format!("{key}.json"))
}
fn directory() -> PathBuf {
    storage::data_dir().join("engine-components")
}
fn read(directory: &Path, engine: &Path, stamp: &Stamp) -> Option<Summary> {
    let saved: Saved = storage::read_json(&location(directory, engine))?;
    (saved.format == FORMAT && saved.stamp == *stamp).then_some(saved.summary)
}
fn write(directory: &Path, engine: &Path, stamp: &Stamp, summary: &Summary) {
    // A summary that cannot be saved is only slower next time.
    let _ = storage::write_json(
        &location(directory, engine),
        &Saved {
            format: FORMAT,
            stamp: stamp.clone(),
            summary: summary.clone(),
        },
    );
}

/// Saved sizes for `engine`, or sizes from `prepare` when none match its files.
fn load_from(
    directory: &Path,
    engine: &Path,
    prepare: impl Fn() -> Result<Plan, String>,
) -> Result<(Stamp, Summary), String> {
    let mut stamp = Stamp::read(engine);
    if let Some(summary) = read(directory, engine, &stamp) {
        return Ok((stamp, summary));
    }
    let mut summary = Summary::new(&prepare()?);
    let after = Stamp::read(engine);
    if after != stamp {
        // Preparing saved a manifest, or an engine operation finished meanwhile.
        // Never file sizes from the old manifest under the new one's stamp.
        stamp = after;
        summary = Summary::new(&prepare()?);
    }
    if Stamp::read(engine) == stamp {
        write(directory, engine, &stamp, &summary);
    }
    Ok((stamp, summary))
}
pub fn load(
    engine: &Installation,
    session: Option<&crate::epic::Session>,
    snapshot: &Snapshot,
) -> Result<(Stamp, Summary), String> {
    load_from(&directory(), Path::new(&engine.path), || {
        maintenance::prepare(engine, session, snapshot)
    })
}
/// Sizes that need no account or network: engines whose manifest is already saved.
pub fn load_local(engine: &Installation) -> Option<(Stamp, Summary)> {
    Path::new(&engine.path)
        .join(maintenance::RECORD)
        .is_file()
        .then(|| load(engine, None, &Snapshot::default()).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildpatch::{Chunk, File, Manifest, Part};
    use std::collections::HashSet;

    fn plan(selected: &[&str]) -> Plan {
        let file = |name: &str, tags: &[&str], parts: &[(&str, u32)]| File {
            name: name.into(),
            tags: tags.iter().map(|t| (*t).into()).collect(),
            parts: parts
                .iter()
                .map(|(guid, size)| Part {
                    guid: (*guid).into(),
                    offset: 0,
                    size: *size,
                })
                .collect(),
            ..Default::default()
        };
        let chunk = |guid: &str, size| {
            (
                guid.to_owned(),
                Chunk {
                    guid: guid.into(),
                    size,
                    ..Default::default()
                },
            )
        };
        Plan {
            manifest: Manifest {
                files: vec![
                    file("core", &[], &[("a", 100), ("b", 20)]),
                    file("ios", &["platform_IOS"], &[("b", 5), ("c", 30)]),
                    file(
                        "apple",
                        &["platform_IOS", "platform_TVOS"],
                        &[("c", 7), ("d", 11)],
                    ),
                    file("tvos", &["platform_TVOS"], &[("d", 13), ("e", 17)]),
                ],
                chunks: [
                    chunk("a", 50),
                    chunk("b", 9),
                    chunk("c", 8),
                    chunk("d", 7),
                    chunk("e", 6),
                ]
                .into_iter()
                .collect(),
                ..Default::default()
            },
            bases: vec![],
            target: PathBuf::new(),
            tags: vec![],
            selected: selected.iter().map(|t| (*t).into()).collect(),
        }
    }

    #[test]
    fn totals_match_the_full_manifest_for_every_selection() {
        let choices: [&[&str]; 4] = [
            &[],
            &["platform_IOS"],
            &["platform_TVOS"],
            &["platform_IOS", "platform_TVOS"],
        ];
        let summary = Summary::new(&plan(&[]));
        assert_eq!(summary.tags, ["platform_IOS", "platform_TVOS"]);
        assert_eq!(summary.core_size(), 120);
        assert_eq!(summary.size("platform_IOS"), 35 + 18);
        for installed in choices {
            let old = plan(installed);
            let kept: HashSet<_> = old.files().iter().map(|f| f.name.clone()).collect();
            for selected in choices {
                let new = plan(selected);
                let bytes = |skip: &HashSet<String>| -> u64 {
                    new.files()
                        .iter()
                        .filter(|f| !skip.contains(&f.name))
                        .flat_map(|f| f.parts.iter().map(|p| p.guid.as_str()))
                        .collect::<HashSet<_>>()
                        .iter()
                        .map(|guid| new.manifest.chunks[*guid].size)
                        .sum()
                };
                assert_eq!(summary.disk(&new.selected), new.sizes().0);
                assert_eq!(
                    summary.download(&new.selected, Some(&old.selected)),
                    bytes(&kept),
                    "{installed:?} to {selected:?}"
                );
                assert_eq!(
                    summary.download(&new.selected, None),
                    bytes(&HashSet::new())
                );
            }
        }
    }

    #[test]
    fn saved_sizes_are_reused_until_the_engine_changes() {
        let temp = tempfile::tempdir().unwrap();
        let engine = temp.path().join("UE_5.8");
        let cache = temp.path().join("cache");
        std::fs::create_dir_all(engine.join("Engine/Build")).unwrap();
        let version = engine.join("Engine/Build/Build.version");
        std::fs::write(&version, b"one").unwrap();
        let (_, first) =
            load_from(&cache, &engine, || Ok(plan(&["platform_IOS"]))).expect("prepared");
        let (_, second) =
            load_from(&cache, &engine, || panic!("manifest parsed again")).expect("saved");
        assert_eq!(first, second);
        std::fs::write(&version, b"changed").unwrap();
        let (_, third) = load_from(&cache, &engine, || Ok(plan(&[]))).expect("prepared again");
        assert!(third.selected.is_empty());
        std::fs::write(location(&cache, &engine), b"damaged").unwrap();
        assert!(load_from(&cache, &engine, || Err("read the manifest".into())).is_err());
    }
}
