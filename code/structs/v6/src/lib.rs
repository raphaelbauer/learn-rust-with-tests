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
    fn area_of_shapes() {
        struct AreaTest {
            shape: Box<dyn Shape>,
            want: f64,
        }

        let area_tests = [
            AreaTest {
                shape: Box::new(Rectangle {
                    width: 12.0,
                    height: 6.0,
                }),
                want: 72.0,
            },
            AreaTest {
                shape: Box::new(Circle { radius: 10.0 }),
                want: 314.1592653589793,
            },
        ];

        for test in area_tests {
            assert_eq!(test.shape.area(), test.want);
        }
    }
}
