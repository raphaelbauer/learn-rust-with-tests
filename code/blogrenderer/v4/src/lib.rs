use std::io::{self, Write};

use askama::Template;

pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}

#[derive(Template)]
#[template(path = "blog.html")]
struct PostPage<'a> {
    post: &'a Post,
}

/// Turns posts into HTML pages.
#[derive(Debug, Default)]
pub struct PostRenderer;

impl PostRenderer {
    pub fn new() -> Self {
        PostRenderer
    }

    pub fn render(&self, w: &mut impl Write, post: &Post) -> io::Result<()> {
        PostPage { post }.write_into(w)
    }
}
