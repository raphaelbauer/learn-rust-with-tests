//! The blogposts library: turns a folder of markdown files into blog posts.

use std::error::Error;
use std::path::PathBuf;
use std::str::Lines;
use std::{fmt, fs, io};

/// Somewhere we can read files from.
pub trait FileSystem {
    /// The names of the files in the directory, in alphabetical order.
    fn read_dir(&self) -> io::Result<Vec<String>>;

    /// The contents of the file called `name`.
    fn read_file(&self, name: &str) -> io::Result<String>;
}

/// A [`FileSystem`] backed by a real directory on disk.
pub struct DirFileSystem {
    root: PathBuf,
}

impl DirFileSystem {
    /// Reads files from the directory at `root`.
    pub fn new(root: impl Into<PathBuf>) -> Self {
        DirFileSystem { root: root.into() }
    }
}

impl FileSystem for DirFileSystem {
    fn read_dir(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if entry.file_type()?.is_file() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        Ok(names)
    }

    fn read_file(&self, name: &str) -> io::Result<String> {
        fs::read_to_string(self.root.join(name))
    }
}

/// A blog post.
#[derive(Debug, PartialEq)]
pub struct Post {
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub body: String,
}

/// Everything that can go wrong while reading posts.
#[derive(Debug)]
pub enum PostError {
    /// The file system couldn't list the directory or read a file.
    Io(io::Error),
    /// A post is missing the metadata line that starts with this prefix.
    MissingMetadata(&'static str),
}

impl fmt::Display for PostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PostError::Io(err) => write!(f, "could not read the posts: {err}"),
            PostError::MissingMetadata(prefix) => {
                write!(f, "a post has no line starting with {prefix:?}")
            }
        }
    }
}

impl Error for PostError {}

impl From<io::Error> for PostError {
    fn from(err: io::Error) -> Self {
        PostError::Io(err)
    }
}

const TITLE_SEPARATOR: &str = "Title: ";
const DESCRIPTION_SEPARATOR: &str = "Description: ";
const TAGS_SEPARATOR: &str = "Tags: ";

/// Creates a post for each file in `file_system`.
pub fn posts_from_fs(file_system: &impl FileSystem) -> Result<Vec<Post>, PostError> {
    let names = file_system.read_dir()?;

    let mut posts = Vec::new();
    for name in names {
        posts.push(get_post(file_system, &name)?);
    }
    Ok(posts)
}

fn get_post(file_system: &impl FileSystem, name: &str) -> Result<Post, PostError> {
    let contents = file_system.read_file(name)?;
    new_post(&contents)
}

fn new_post(contents: &str) -> Result<Post, PostError> {
    let mut lines = contents.lines();

    let mut read_meta_line = |tag_name: &'static str| {
        let line = lines.next().unwrap_or_default();
        line.strip_prefix(tag_name)
            .map(String::from)
            .ok_or(PostError::MissingMetadata(tag_name))
    };

    Ok(Post {
        title: read_meta_line(TITLE_SEPARATOR)?,
        description: read_meta_line(DESCRIPTION_SEPARATOR)?,
        tags: read_meta_line(TAGS_SEPARATOR)?
            .split(", ")
            .map(String::from)
            .collect(),
        body: read_body(lines),
    })
}

fn read_body(mut lines: Lines<'_>) -> String {
    lines.next(); // skip the `---` separator
    lines.collect::<Vec<_>>().join("\n")
}
