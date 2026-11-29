/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! IPA file format support, allowing it to be used as part of the guest
//! filesystem.
use crate::fs::{FsNode, GuestPath};
use crate::libc::time::{calendar_date_to_timestamp, time_t, tm};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use zip::result::ZipError;
use zip::ZipArchive;

/// A helper struct to build an FsNode with files and directories coming in
/// arbitrary order. This is required, because ZIP files are allowed to store
/// entries in arbitrary order.
struct FsNodeBuilder {
    root: FsNode,
}

impl FsNodeBuilder {
    fn new() -> Self {
        Self {
            root: FsNode::dir(),
        }
    }

    fn find_or_make_directory(&mut self, path: &GuestPath) -> &mut FsNode {
        let mut current = &mut self.root;
        for part in path.as_str().split('/') {
            if part.is_empty() {
                continue;
            }
            assert_ne!(part, "..", "unexpected .. in path: {path:?}");
            let FsNode::Directory { children, .. } = current else {
                panic!("expected directory, got {current:?}");
            };

            let next = children.entry(part.to_string()).or_insert_with(FsNode::dir);
            current = next;
        }
        current
    }

    fn add_file(&mut self, path: &GuestPath, node: FsNode) {
        let (parent_name, file_name) = path.parent_and_file_name().unwrap();
        assert_ne!(file_name, "..", "unexpected .. in path: {path:?}");
        let dir = self.find_or_make_directory(parent_name);
        let FsNode::Directory { children, .. } = dir else {
            panic!("expected directory, got {dir:?}");
        };

        children.insert(file_name.to_string(), node);
    }

    fn add_directory(&mut self, path: &GuestPath) {
        self.find_or_make_directory(path);
    }

    fn build(self) -> FsNode {
        self.root
    }
}

/// Represents an open app bundle, either a directory or a zip file.
pub enum BundleData {
    HostDirectory(PathBuf),
    Zip {
        zip: ZipArchive<std::fs::File>,
        /// Path to the app bundle inside the zip file.
        /// It should be `"Payload/<app name>.app"` (no trailing slash!).
        bundle_path: String,
    },
}

impl BundleData {
    fn validate_ipa_entry_name(name: &str) -> Result<(), String> {
        // ZIP names use forward slashes. Reject every alternate or ambiguous
        // spelling before exposing any entry through the guest filesystem.
        if name.is_empty()
            || name.starts_with('/')
            || name.contains('\\')
            || name.contains('\0')
            || name.contains(':')
        {
            return Err(format!("Unsafe IPA entry path: {name:?}"));
        }
        for component in name.trim_end_matches('/').split('/') {
            if component.is_empty() || component == "." || component == ".." {
                return Err(format!("Unsafe IPA entry path: {name:?}"));
            }
        }
        Ok(())
    }

    fn find_bundle_path_in_archive(zip: &mut ZipArchive<std::fs::File>) -> Result<String, String> {
        for i in 0..zip.len() {
            let file = zip
                .by_index(i)
                .map_err(|e| format!("Could not open IPA archive entry: {e}"))?;
            let path = file.name();
            if let Some(name) = path
                .strip_prefix("Payload/")
                .and_then(|path| path.split_once('/'))
                .and_then(|(name, _)| name.strip_suffix(".app"))
            {
                return Ok(format!("Payload/{name}.app"));
            }
        }
        Err("no app bundle found in the IPA archive".to_string())
    }

    pub fn bundle_name(&self) -> &str {
        match self {
            BundleData::HostDirectory(bundle_path) => {
                bundle_path.file_stem().unwrap().to_str().unwrap()
            }
            BundleData::Zip { bundle_path, .. } => bundle_path
                .rsplit_once('/')
                .unwrap()
                .1
                .strip_suffix(".app")
                .unwrap(),
        }
    }

    pub fn open_host_dir(path: &Path) -> Result<BundleData, String> {
        Ok(BundleData::HostDirectory(path.to_path_buf()))
    }

    pub fn open_ipa(path: &Path) -> Result<BundleData, String> {
        let file =
            std::fs::File::open(path).map_err(|e| format!("Could not open IPA file: {e}"))?;
        let mut zip =
            ZipArchive::new(file).map_err(|e| format!("Could not open IPA archive: {e}"))?;
        if zip.len() > 100_000 {
            return Err("IPA archive has too many entries".to_string());
        }
        let mut expanded_bytes = 0u64;
        let mut has_code_resources_link = false;
        for i in 0..zip.len() {
            let mut entry = zip
                .by_index(i)
                .map_err(|e| format!("Could not inspect IPA entry {i}: {e}"))?;
            Self::validate_ipa_entry_name(entry.name())?;
            if entry.unix_mode().is_some_and(|mode| mode & 0o170000 == 0o120000) {
                // The verified DMC4 IPA contains this one internal CodeResources
                // link. All other links are rejected; no host extraction occurs.
                if entry.name() != "Payload/devil4us.app/CodeResources" || entry.size() > 64 {
                    return Err(format!("IPA archive contains an unsupported symbolic link: {:?}", entry.name()));
                }
                let mut target = String::new();
                entry.read_to_string(&mut target)
                    .map_err(|e| format!("Could not read IPA symbolic link: {e}"))?;
                if target != "_CodeSignature/CodeResources" {
                    return Err("IPA CodeResources link has an unsafe target".to_string());
                }
                has_code_resources_link = true;
            }
            expanded_bytes = expanded_bytes
                .checked_add(entry.size())
                .ok_or_else(|| "IPA expanded size overflows".to_string())?;
            if entry.size() > 512 * 1024 * 1024 || expanded_bytes > 1024 * 1024 * 1024 {
                return Err("IPA archive exceeds safe expanded size limits".to_string());
            }
        }
        if has_code_resources_link
            && !zip.file_names().any(|name| {
                name == "Payload/devil4us.app/_CodeSignature/CodeResources"
            })
        {
            return Err("IPA CodeResources link target is missing".to_string());
        }
        let bundle_path = Self::find_bundle_path_in_archive(&mut zip)?;
        Ok(BundleData::Zip { zip, bundle_path })
    }

    pub fn open_any(path: &Path) -> Result<BundleData, String> {
        if path.is_file()
            && path
                .extension()
                .map(|ext| ext.eq_ignore_ascii_case("ipa"))
                .unwrap_or(false)
        {
            Ok(Self::open_ipa(path)?)
        } else if path.is_dir() {
            Ok(Self::open_host_dir(path)?)
        } else {
            Err(format!(
                "{} is not a directory or an IPA file",
                path.display()
            ))
        }
    }

    pub(super) fn into_fs_node(self) -> FsNode {
        match self {
            BundleData::HostDirectory(path) => FsNode::from_host_dir(&path, false),
            BundleData::Zip { zip, bundle_path } => {
                let archive = Rc::new(RefCell::new(zip));
                let archive_cache = Rc::new(RefCell::new(HashMap::new()));
                let metadata_map = Rc::new(RefCell::new(HashMap::new()));

                let mut archive_guard = (*archive).borrow_mut();
                let code_resources_target = archive_guard
                    .file_names()
                    .position(|name| name == "Payload/devil4us.app/_CodeSignature/CodeResources");

                let mut builder = FsNodeBuilder::new();
                for i in 0..archive_guard.len() {
                    let file = archive_guard.by_index(i).unwrap(); // TODO: report IO error?
                    let name = file.name();
                    if let Some(path) = name.strip_prefix(&bundle_path) {
                        let path = GuestPath::new(path);
                        if file.is_dir() {
                            builder.add_directory(path);
                        } else {
                            builder.add_file(
                                path,
                                FsNode::bundle_zip_file(IpaFileRef {
                                    archive: archive.clone(),
                                    archive_files_cache: archive_cache.clone(),
                                    metadata_map: metadata_map.clone(),
                                    index: if name == "Payload/devil4us.app/CodeResources" {
                                        code_resources_target.expect("validated IPA is missing CodeResources target")
                                    } else {
                                        i
                                    },
                                }),
                            );
                        }
                    }
                }
                builder.build()
            }
        }
    }

    pub fn read_plist(&mut self) -> Result<Vec<u8>, String> {
        match self {
            BundleData::HostDirectory(path) => {
                std::fs::read(path.join("Info.plist")).map_err(|e| {
                    format!("Could not read Info.plist from the app bundle directory: {e}")
                })
            }
            BundleData::Zip { zip, bundle_path } => {
                let mut file = zip
                    .by_name(&format!("{bundle_path}/Info.plist"))
                    .map_err(|e| format!("Could not open Info.plist from the IPA archive: {e}"))?;
                let mut buf = Vec::new();
                file.read_to_end(&mut buf)
                    .map_err(|e| format!("Could not read Info.plist from the IPA archive: {e}"))?;
                Ok(buf)
            }
        }
    }
}

#[cfg(test)]
mod switch_ipa_path_tests {
    use super::BundleData;

    #[test]
    fn accepts_normal_bundle_entries() {
        for path in [
            "Payload/devil4us.app/Info.plist",
            "Payload/devil4us.app/Resources/",
            "Payload/devil4us.app/CodeResources",
        ] {
            assert!(BundleData::validate_ipa_entry_name(path).is_ok());
        }
    }

    #[test]
    fn rejects_ambiguous_or_traversing_entries() {
        for path in [
            "", "/Payload/game.app/file", "Payload/../outside", "Payload/./game.app",
            "Payload//game.app", "Payload\\game.app", "C:/outside", "Payload/game.app/\0evil",
        ] {
            assert!(BundleData::validate_ipa_entry_name(path).is_err(), "{path:?}");
        }
    }

    #[test]
    fn accepts_private_test_ipa_when_supplied() {
        let Some(path) = std::env::var_os("DMC4_TEST_IPA") else {
            return;
        };
        let bundle = BundleData::open_ipa(std::path::Path::new(&path)).unwrap();
        assert_eq!(bundle.bundle_name(), "devil4us");
    }
}

#[derive(Debug)]
struct ArchivedFileMetadata {
    /// Unix timestamp of file modification
    last_modified: i64,
    /// Uncompressed file size
    size: u64,
}

/// Shared (refcounted) copy of the decompressed version of a file in an IPA.
///
/// Seeking in compressed files is hard, so the simple solution is to read the
/// whole file into memory. This is shared so having multiple copies of the same
/// file open won't waste memory.
type DecompressedFile = Rc<[u8]>;

/// Represents a file inside an IPA bundle that can be opened.
#[derive(Debug)]
pub struct IpaFileRef {
    archive: Rc<RefCell<ZipArchive<std::fs::File>>>,
    archive_files_cache: Rc<RefCell<HashMap<usize, DecompressedFile>>>,
    metadata_map: Rc<RefCell<HashMap<usize, ArchivedFileMetadata>>>,
    index: usize,
}

impl IpaFileRef {
    pub fn open(&self) -> IpaFile {
    let _profile=crate::performance::scope(crate::performance::Bucket::Ipa,"open");
        // Some games, like THPS2, use a single resource bundle file which is
        // opened each time a new game resource is being read.
        // As IPA is basically an archive, this pattern requires unzipping to be
        // done each time, which is extremely slow.
        // The solution here is to cache unzipped data in memory, which should
        // be OK as early iOS IPA files are relatively small in size.
        let mut archive_cache = (*self.archive_files_cache).borrow_mut();
        archive_cache.entry(self.index).or_insert_with(|| {
            let mut archive = (*self.archive).borrow_mut();
            let mut file = match archive.by_index(self.index) {
                Ok(file) => file,
                Err(ZipError::Io(e)) => {
                    // this is a runtime error, which we __probably__ should not
                    // bubble up to the guest
                    panic!("IO error while opening file from IPA bundle: {e}")
                }
                // anything other than IO error is a bug in the code, we should
                // always have a valid index
                Err(e) => panic!("BUG: could not open file from IPA bundle: {e}"),
            };
            let mut metadata_map = (*self.metadata_map).borrow_mut();
            assert!(!metadata_map.contains_key(&self.index));
            let modified = file.last_modified();
            // This is not the cleanest way!
            // TODO: just use `time` or `chrono` crates for time conversions
            // (this also entails a lot of refactoring in [crate::libc:time])
            let tm = tm::from(
                modified.year(),
                modified.month(),
                modified.day(),
                modified.hour(),
                modified.minute(),
                modified.second(),
            );
            let timestamp = calendar_date_to_timestamp(tm);
            metadata_map.insert(
                self.index,
                ArchivedFileMetadata {
                    last_modified: timestamp.into(),
                    size: file.size(),
                },
            );
            let mut buf = Vec::new();
            file.read_to_end(&mut buf).unwrap();
            Rc::from(buf)
        });
        let cached_file = Rc::clone(archive_cache.get(&self.index).unwrap());
        IpaFile {
            file: Cursor::new(cached_file),
        }
    }

    pub fn get_last_modified(&self) -> time_t {
        if !self.metadata_map.borrow().contains_key(&self.index) {
            // This will force metadata loading
            // TODO: get metadata without reading the file
            _ = self.open();
        }
        self.metadata_map
            .borrow()
            .get(&self.index)
            .unwrap()
            .last_modified
            .try_into()
            .unwrap()
    }
    pub fn get_size(&self) -> u64 {
        if !self.metadata_map.borrow().contains_key(&self.index) {
            // This will force metadata loading
            // TODO: get metadata without reading the file
            _ = self.open();
        }
        self.metadata_map.borrow().get(&self.index).unwrap().size
    }
}

/// Represents an opened file in an IPA bundle.
pub struct IpaFile {
    file: Cursor<DecompressedFile>,
}

impl Debug for IpaFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IpaFile")
            .field("size", &self.file.get_ref().len())
            .finish()
    }
}

impl Read for IpaFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.file.read(buf)
    }
}

impl std::io::Seek for IpaFile {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.file.seek(pos)
    }
}
