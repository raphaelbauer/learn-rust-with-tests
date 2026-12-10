use blogrenderer_v5::{Post, PostRenderer};

#[test]
fn converts_a_single_post_into_html() {
    // given
    let renderer = PostRenderer::new();
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };
    let mut buffer = Vec::new();

    // when
    renderer
        .render(&mut buffer, &post)
        .expect("rendering should not fail");

    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    insta::assert_snapshot!(html);
}

#[test]
fn renders_an_index_of_posts() {
    // given
    let renderer = PostRenderer::new();
    let posts = vec![
        Post {
            title: "Hello World".to_string(),
            ..Default::default()
        },
        Post {
            title: "Hello World 2".to_string(),
            ..Default::default()
        },
    ];
    let mut buffer = Vec::new();

    // when
    renderer
        .render_index(&mut buffer, &posts)
        .expect("rendering should not fail");

    // then
    let html = String::from_utf8(buffer).expect("output should be UTF-8");
    insta::assert_snapshot!(html);
}
