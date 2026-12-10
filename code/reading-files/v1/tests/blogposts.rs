use std::collections::BTreeMap;
use std::io;

use reading_files_v1::{FileSystem, posts_from_fs};

/// An in-memory file system for tests: maps file names to their contents.
struct MapFileSystem(BTreeMap<&'static str, &'static str>);

impl FileSystem for MapFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Ok(self.0.keys().map(|name| name.to_string()).collect())
    }
}

#[test]
fn creates_a_post_for_each_file() {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", "hi"),
        ("hello-world2.md", "hola"),
    ]));

    let posts = posts_from_fs(&fs);

    assert_eq!(posts.len(), fs.0.len());
}
