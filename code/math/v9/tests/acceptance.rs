use math_v9::{Time, svg_writer};
use serde::Deserialize;

/// The parts of an SVG document that our tests care about.
#[derive(Debug, Deserialize)]
struct Svg {
    #[serde(rename = "line", default)]
    lines: Vec<Line>,
}

#[derive(Debug, Deserialize, PartialEq)]
struct Line {
    #[serde(rename = "@x1")]
    x1: f64,
    #[serde(rename = "@y1")]
    y1: f64,
    #[serde(rename = "@x2")]
    x2: f64,
    #[serde(rename = "@y2")]
    y2: f64,
}

#[test]
fn draws_the_second_hand() {
    assert_draws_line(Time::new(0, 0, 0), line(150.0, 150.0, 150.0, 60.0));
    assert_draws_line(Time::new(0, 0, 30), line(150.0, 150.0, 150.0, 240.0));
}

#[test]
fn draws_the_minute_hand() {
    assert_draws_line(Time::new(0, 0, 0), line(150.0, 150.0, 150.0, 70.0));
}

#[test]
#[ignore = "work in progress: needs the maths for the hour hand"]
fn draws_the_hour_hand() {
    assert_draws_line(Time::new(6, 0, 0), line(150.0, 150.0, 150.0, 200.0));
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64) -> Line {
    Line { x1, y1, x2, y2 }
}

#[track_caller]
fn assert_draws_line(time: Time, want: Line) {
    let svg = render(time);

    assert!(
        svg.lines.contains(&want),
        "at {time:?}, expected to find the line {want:?} in the SVG lines {:?}",
        svg.lines
    );
}

fn render(time: Time) -> Svg {
    let mut buffer = Vec::new();
    svg_writer(&mut buffer, time).expect("writing to a Vec<u8> never fails");

    quick_xml::de::from_reader(buffer.as_slice()).expect("the clock should be valid XML")
}
