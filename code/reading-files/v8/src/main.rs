//! Prints the posts found in a directory (`posts` by default).

use std::env;

use reading_files_v8::{DirFileSystem, PostError, posts_from_fs};

fn main() -> Result<(), PostError> {
    let dir = env::args().nth(1).unwrap_or_else(|| "posts".to_string());

    let posts = posts_from_fs(&DirFileSystem::new(dir))?;

    println!("{posts:#?}");
    Ok(())
}
