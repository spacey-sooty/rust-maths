pub trait Unit<U> {
    fn conversion_factor() -> f64;
    fn get_as_si(&self) -> f64;
    fn new(value: f64) -> Self;
    fn convert<T: Unit<U>>(&self) -> T {
        T::new(self.get_as_si() / T::conversion_factor())
    }
}

#[macro_export]
macro_rules! create_unit_type {
    ($name:ident, $unit_type:ty, $conversion_factor:expr) => {
        #[derive(Debug)]
        pub struct $name {
            pub value: f64,
        }

        impl Unit<$unit_type> for $name {
            fn conversion_factor() -> f64 {
                $conversion_factor
            }

            fn get_as_si(&self) -> f64 {
                self.value * $conversion_factor
            }

            fn new(value: f64) -> Self {
                $name { value }
            }
        }

        impl<U: Unit<$unit_type>> std::cmp::PartialEq<U> for $name {
            fn eq(&self, other: &U) -> bool {
                self.get_as_si() == other.get_as_si()
            }

            fn ne(&self, other: &U) -> bool {
                self.get_as_si() != other.get_as_si()
            }
        }

        impl<U: Unit<$unit_type>> std::ops::Add<U> for $name {
            type Output = $name;

            fn add(self, _rhs: U) -> $name {
                Self::new((self.get_as_si() + _rhs.get_as_si()) * Self::conversion_factor())
            }
        }

        impl<U: Unit<$unit_type>> std::ops::Sub<U> for $name {
            type Output = $name;

            fn sub(self, _rhs: U) -> $name {
                Self::new((self.get_as_si() - _rhs.get_as_si()) * Self::conversion_factor())
            }
        }

        impl std::ops::Mul<f64> for $name {
            type Output = $name;

            fn mul(self, _rhs: f64) -> $name {
                Self::new(self.value * _rhs)
            }
        }

        impl std::ops::Div<f64> for $name {
            type Output = $name;

            fn div(self, _rhs: f64) -> $name {
                Self::new(self.value / _rhs)
            }
        }
    };
}

mod angle {
    use crate::units::Unit;
    use std::f64::consts::PI;

    struct Angle;
    create_unit_type!(Radians, Angle, 1.0);
    create_unit_type!(Rotations, Angle, 2.0 * PI);
    create_unit_type!(Degrees, Angle, PI / 180.0);

    #[cfg(test)]
    mod tests {
        use crate::units::angle::*;

        #[test]
        fn test_radians() {
            let rad = Radians::new(16.5);
            assert_eq!(rad.value, rad.get_as_si());

            let rad = Radians::new(PI);
            assert_eq!(rad.convert::<Rotations>().value, 0.5);

            let rad = Radians::new(PI);
            assert_eq!(rad.convert::<Degrees>().value, 180.0);
        }

        #[test]
        fn test_rotations() {
            let rot = Rotations::new(1.0);
            assert_eq!(rot.get_as_si(), 2.0 * PI);

            let rot = Rotations::new(1.0);
            assert_eq!(rot.convert::<Radians>().value, 2.0 * PI);

            let rot = Rotations::new(1.0);
            assert_eq!(rot.convert::<Degrees>().value, 360.0);
        }

        #[test]
        fn test_degrees() {
            let deg = Degrees::new(180.0);
            assert_eq!(PI, deg.get_as_si());

            let deg = Degrees::new(180.0);
            assert_eq!(deg.convert::<Rotations>().value, 0.5);

            let deg = Degrees::new(180.0);
            assert_eq!(deg.convert::<Radians>().value, PI);
        }

        #[test]
        fn test_operators() {
            let deg = Degrees::new(180.0);
            let rad = Radians::new(PI);

            assert_eq!(rad + deg, Radians::new(2.0 * PI));

            let deg = Degrees::new(180.0);
            let rad = Radians::new(PI);
            assert_eq!(rad - deg, Radians::new(0.0));

            let deg = Degrees::new(180.0);
            assert_eq!(deg * 2.0, Degrees::new(360.0));

            let deg = Degrees::new(360.0);
            assert_eq!(deg / 2.0, Degrees::new(180.0));
        }
    }
}
