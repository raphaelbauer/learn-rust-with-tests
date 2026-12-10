use std::error::Error;
use std::fs;

use reading_files_v8::{DirFileSystem, Post, posts_from_fs};

#[test]
fn reads_posts_from_a_real_directory() -> Result<(), Box<dyn Error>> {
    // given
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("hello world.md"),
        "Title: Hello, Rust
Description: The very first post
Tags: tdd, rust
---
Hello world!

Everything after the `---` line is the body of the post.",
    )?;
    fs::create_dir(dir.path().join("drafts"))?;

    // when
    let posts = posts_from_fs(&DirFileSystem::new(dir.path()))?;

    // then
    assert_eq!(
        posts,
        vec![Post {
            title: "Hello, Rust".to_string(),
            description: "The very first post".to_string(),
            tags: vec!["tdd".to_string(), "rust".to_string()],
            body: "Hello world!\n\nEverything after the `---` line is the body of the post."
                .to_string(),
        }]
    );
    Ok(())
}

#[test]
fn fails_when_the_directory_does_not_exist() {
    let result = posts_from_fs(&DirFileSystem::new("/this/directory/does/not/exist"));

    assert!(result.is_err());
}
