//! The blogposts library: turns a folder of markdown files into blog posts.

use std::io;
use std::str::Lines;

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
    pub description: String,
    pub tags: Vec<String>,
    pub body: String,
}

const TITLE_SEPARATOR: &str = "Title: ";
const DESCRIPTION_SEPARATOR: &str = "Description: ";
const TAGS_SEPARATOR: &str = "Tags: ";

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
    let mut lines = contents.lines();

    let mut read_meta_line = |tag_name: &str| {
        let line = lines.next().unwrap_or_default();
        line.strip_prefix(tag_name).unwrap_or(line).to_string()
    };

    Post {
        title: read_meta_line(TITLE_SEPARATOR),
        description: read_meta_line(DESCRIPTION_SEPARATOR),
        tags: read_meta_line(TAGS_SEPARATOR)
            .split(", ")
            .map(String::from)
            .collect(),
        body: read_body(lines),
    }
}

fn read_body(mut lines: Lines<'_>) -> String {
    lines.next(); // skip the `---` separator
    lines.collect::<Vec<_>>().join("\n")
}
