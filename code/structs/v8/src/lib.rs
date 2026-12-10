use std::f64::consts::PI;
use std::fmt::Debug;

pub trait Shape: Debug {
    fn area(&self) -> f64;
}

#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

#[derive(Debug)]
pub struct Circle {
    pub radius: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
}

#[derive(Debug)]
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        0.5 * self.base * self.height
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
    fn area_of_shapes() {
        struct AreaTest {
            name: &'static str,
            shape: Box<dyn Shape>,
            has_area: f64,
        }

        let area_tests = [
            AreaTest {
                name: "Rectangle",
                shape: Box::new(Rectangle {
                    width: 12.0,
                    height: 6.0,
                }),
                has_area: 72.0,
            },
            AreaTest {
                name: "Circle",
                shape: Box::new(Circle { radius: 10.0 }),
                has_area: 314.1592653589793,
            },
            AreaTest {
                name: "Triangle",
                shape: Box::new(Triangle {
                    base: 12.0,
                    height: 6.0,
                }),
                has_area: 36.0,
            },
        ];

        for test in area_tests {
            let got = test.shape.area();

            assert_eq!(got, test.has_area, "{}: {:?}", test.name, test.shape);
        }
    }
}
