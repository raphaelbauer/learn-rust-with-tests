use std::hint::black_box;
use std::io;

use blogrenderer_v6::{Post, PostRenderer};
use criterion::{Criterion, criterion_group, criterion_main};

fn render_a_post(c: &mut Criterion) {
    let post = Post {
        title: "hello world".to_string(),
        description: "This is a description".to_string(),
        body: "This is a post".to_string(),
        tags: vec!["rust".to_string(), "tdd".to_string()],
    };

    let renderer = PostRenderer::new();

    c.bench_function("render a post", |b| {
        b.iter(|| renderer.render(&mut io::sink(), black_box(&post)))
    });
}

criterion_group!(benches, render_a_post);
criterion_main!(benches);
