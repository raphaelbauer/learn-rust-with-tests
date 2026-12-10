use std::io::{self, Write};

use askama::Template;
use pulldown_cmark::{Options, Parser, html};

#[derive(Debug, Default)]
pub struct Post {
    pub title: String,
    pub description: String,
    pub body: String,
    pub tags: Vec<String>,
}

impl Post {
    /// The title in a form that can be used in a URL: lower case, with hyphens instead of spaces.
    pub fn sanitised_title(&self) -> String {
        self.title.to_lowercase().replace(' ', "-")
    }
}

#[derive(Template)]
#[template(path = "blog.html")]
struct PostPage<'a> {
    post: &'a Post,
    html_body: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage<'a> {
    posts: &'a [Post],
}

/// Turns posts into HTML pages.
#[derive(Debug)]
pub struct PostRenderer {
    markdown_options: Options,
}

impl PostRenderer {
    pub fn new() -> Self {
        PostRenderer {
            markdown_options: Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH,
        }
    }

    pub fn render(&self, w: &mut impl Write, post: &Post) -> io::Result<()> {
        let page = PostPage {
            post,
            html_body: self.markdown_to_html(&post.body),
        };
        page.write_into(w)
    }

    pub fn render_index(&self, w: &mut impl Write, posts: &[Post]) -> io::Result<()> {
        IndexPage { posts }.write_into(w)
    }

    fn markdown_to_html(&self, markdown: &str) -> String {
        let parser = Parser::new_ext(markdown, self.markdown_options);
        let mut html_body = String::new();
        html::push_html(&mut html_body, parser);
        html_body
    }
}

impl Default for PostRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitised_title_is_lower_case_with_hyphens_instead_of_spaces() {
        let post = Post {
            title: "Hello World 2".to_string(),
            ..Default::default()
        };

        assert_eq!(post.sanitised_title(), "hello-world-2");
    }
}
