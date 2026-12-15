use std::fmt::{Debug, Display};
use std::str::FromStr;

pub(super) fn check<T: FromStr + Display + Debug + Eq>(input: &str) {
    if let Ok(value) = input.parse::<T>() {
        assert_eq!(value.to_string().parse::<T>().ok(), Some(value));
    }
}
