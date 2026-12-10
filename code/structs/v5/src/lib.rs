use std::f64::consts::PI;

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

pub struct Circle {
    pub radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

pub fn perimeter(rectangle: &Rectangle) -> f64 {
    2.0 * (rectangle.width + rectangle.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perimeter_of_a_rectangle() {
        let rectangle = Rectangle {
            width: 10.0,
            height: 10.0,
        };

        let got = perimeter(&rectangle);
        let want = 40.0;

        assert_eq!(got, want);
    }

    #[test]
    fn area_of_a_rectangle() {
        let rectangle = Rectangle {
            width: 12.0,
            height: 6.0,
        };

        check_area(&rectangle, 72.0);
    }

    #[test]
    fn area_of_a_circle() {
        let circle = Circle { radius: 10.0 };

        check_area(&circle, 314.1592653589793);
    }

    #[track_caller]
    fn check_area(shape: &dyn Shape, want: f64) {
        let got = shape.area();

        assert_eq!(got, want);
    }
}
