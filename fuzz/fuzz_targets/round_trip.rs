use std::fmt::{Debug, Display};
use std::str::FromStr;

pub(super) fn check<T>(input: &str) -> Option<T>
where
    T: FromStr + for<'a> TryFrom<&'a str, Error = <T as FromStr>::Err> + Display + Debug + Eq,
{
    if let Ok(value) = input.parse::<T>() {
        assert_eq!(T::try_from(input).ok().as_ref(), Some(&value));
        let formatted = value.to_string();
        assert_eq!(formatted.parse::<T>().ok().as_ref(), Some(&value));
        Some(value)
    } else {
        assert!(T::try_from(input).is_err());
        None
    }
}

pub(super) fn check_code<T>(input: &str) -> Option<T>
where
    T: FromStr
        + for<'a> TryFrom<&'a str, Error = <T as FromStr>::Err>
        + Display
        + AsRef<str>
        + Debug
        + Eq,
{
    let value = check::<T>(input)?;
    assert_eq!(value.as_ref(), value.to_string());
    Some(value)
}
