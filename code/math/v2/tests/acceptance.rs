use math_v2::{Point, Time, second_hand};

#[test]
fn second_hand_at_midnight() {
    let t = Time::new(0, 0, 0);

    let want = Point {
        x: 150.0,
        y: 150.0 - 90.0,
    };
    let got = second_hand(t);

    assert_eq!(got, want);
}

#[test]
#[ignore = "work in progress: needs the maths for the second hand"]
fn second_hand_at_30_seconds() {
    let t = Time::new(0, 0, 30);

    let want = Point {
        x: 150.0,
        y: 150.0 + 90.0,
    };
    let got = second_hand(t);

    assert_eq!(got, want);
}
