//! The blogposts library: turns a folder of markdown files into blog posts.

use std::io;

/// Somewhere we can read files from.
pub trait FileSystem {
    /// The names of the files in the directory, in alphabetical order.
    fn read_dir(&self) -> io::Result<Vec<String>>;

    /// The contents of the file called `name`.
    fn read_file(&self, name: &str) -> io::Result<String>;
}

/// A blog post.
#[derive(Debug, PartialEq)]
pub struct Post {
    pub title: String,
}

/// Creates a post for each file in `file_system`.
pub fn posts_from_fs(file_system: &impl FileSystem) -> io::Result<Vec<Post>> {
    let names = file_system.read_dir()?;

    let mut posts = Vec::new();
    for name in names {
        posts.push(get_post(file_system, &name)?);
    }
    Ok(posts)
}

fn get_post(file_system: &impl FileSystem, name: &str) -> io::Result<Post> {
    let contents = file_system.read_file(name)?;
    Ok(new_post(&contents))
}

fn new_post(contents: &str) -> Post {
    Post {
        title: contents[7..].to_string(),
    }
}
