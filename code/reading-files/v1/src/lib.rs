//! The blogposts library: turns a folder of markdown files into blog posts.

use std::io;

/// Somewhere we can read files from.
pub trait FileSystem {
    /// The names of the files in the directory, in alphabetical order.
    fn read_dir(&self) -> io::Result<Vec<String>>;
}

/// A blog post.
pub struct Post {}

/// Creates a post for each file in `file_system`.
pub fn posts_from_fs(file_system: &impl FileSystem) -> Vec<Post> {
    let names = file_system.read_dir().unwrap_or_default();

    let mut posts = Vec::new();
    for _ in names {
        posts.push(Post {});
    }
    posts
}
