use std::io::{self, Write};

pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}

pub fn render(w: &mut impl Write, post: &Post) -> io::Result<()> {
    write!(w, "<h1>{}</h1>", post.title)
}
