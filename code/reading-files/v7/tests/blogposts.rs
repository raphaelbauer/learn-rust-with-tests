use std::collections::BTreeMap;
use std::io;

use reading_files_v7::{FileSystem, Post, PostError, posts_from_fs};

/// An in-memory file system for tests: maps file names to their contents.
struct MapFileSystem(BTreeMap<&'static str, &'static str>);

impl FileSystem for MapFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Ok(self.0.keys().map(|name| name.to_string()).collect())
    }

    fn read_file(&self, name: &str) -> io::Result<String> {
        match self.0.get(name) {
            Some(contents) => Ok(contents.to_string()),
            None => Err(io::Error::new(io::ErrorKind::NotFound, name)),
        }
    }
}

/// A file system that fails, whatever you ask of it.
struct StubFailingFileSystem;

impl FileSystem for StubFailingFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        Err(io::Error::other("oh no, I always fail"))
    }

    fn read_file(&self, _name: &str) -> io::Result<String> {
        Err(io::Error::other("oh no, I always fail"))
    }
}

const FIRST_POST: &str = "Title: Post 1
Description: Description 1
Tags: tdd, rust
---
Hello
World";

const SECOND_POST: &str = "Title: Post 2
Description: Description 2
Tags: ownership, borrowing
---
B
L
M";

#[test]
fn reads_posts_from_files() -> Result<(), PostError> {
    let fs = MapFileSystem(BTreeMap::from([
        ("hello world.md", FIRST_POST),
        ("hello-world2.md", SECOND_POST),
    ]));

    let posts = posts_from_fs(&fs)?;

    assert_eq!(posts.len(), fs.0.len());
    assert_post(
        &posts[0],
        &Post {
            title: "Post 1".to_string(),
            description: "Description 1".to_string(),
            tags: vec!["tdd".to_string(), "rust".to_string()],
            body: "Hello\nWorld".to_string(),
        },
    );
    Ok(())
}

#[test]
fn passes_on_file_system_errors() {
    let result = posts_from_fs(&StubFailingFileSystem);

    assert!(matches!(result, Err(PostError::Io(_))), "got {result:?}");
}

#[test]
fn reports_a_post_without_a_description() {
    let fs = MapFileSystem(BTreeMap::from([("broken.md", "Title: Post 1\nTags: tdd")]));

    let result = posts_from_fs(&fs);

    assert!(
        matches!(result, Err(PostError::MissingMetadata("Description: "))),
        "got {result:?}"
    );
}

#[track_caller]
fn assert_post(got: &Post, want: &Post) {
    assert_eq!(got, want);
}
