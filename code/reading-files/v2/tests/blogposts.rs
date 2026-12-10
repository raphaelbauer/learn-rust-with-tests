use std::collections::BTreeMap;
use std::io;

use reading_files_v2::{FileSystem, posts_from_fs};

/// An in-memory file system for tests: maps file names to their contents.
struct MapFileSystem(BTreeMap<&'static str, &'static str>);

impl FileSystem for MapFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Ok(self.0.keys().map(|name| name.to_string()).collect())
    }
}

/// A file system that fails, whatever you ask of it.
struct StubFailingFileSystem;

impl FileSystem for StubFailingFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Err(io::Error::other("oh no, I always fail"))
    }
}

#[test]
fn creates_a_post_for_each_file() -> io::Result<()> {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", "hi"),
        ("hello-world2.md", "hola"),
    ]));

    let posts = posts_from_fs(&fs)?;

    assert_eq!(posts.len(), fs.0.len());
    Ok(())
}

#[test]
fn passes_on_file_system_errors() {
    let result = posts_from_fs(&StubFailingFileSystem);

    assert!(result.is_err());
}
