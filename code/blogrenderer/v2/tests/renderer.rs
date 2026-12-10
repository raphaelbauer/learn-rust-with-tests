use blogrenderer_v2::{Post, render};

#[test]
fn converts_a_single_post_into_html() {
    // given
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };
    let mut buffer = Vec::new();

    // when
    render(&mut buffer, &post).expect("rendering should not fail");

    // then
    let got = String::from_utf8(buffer).expect("output should be UTF-8");
    let want = "<h1>hello world</h1>
<p>This is a description</p>
Tags: <ul><li>rust</li><li>tdd</li></ul>";
    assert_eq!(got, want);
}
