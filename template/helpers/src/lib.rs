#![allow(dead_code)]

pub mod combinatorics;
pub mod geometry;
pub mod grid;
pub mod iterator;

pub fn parse_into_fields<T, const LEN: usize, const SEP: char>(input: &str) -> [T; LEN]
where
    T: Copy + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
{
    let split = input.split(SEP).collect::<Vec<&str>>();
    assert_eq!(split.len(), LEN, "field count did not match");
    split
        .into_iter()
        .map(|e| e.parse::<T>().unwrap())
        .collect::<Vec<T>>()
        .as_slice()
        .try_into()
        .unwrap()
}

pub fn parse_into_vec<T, const SEP: char>(input: &str) -> Vec<T>
where
    T: Copy + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
{
    input
        .split(SEP)
        .map(|e| e.parse::<T>().unwrap())
        .collect::<Vec<T>>()
}

pub fn number_of_digits(num: usize) -> u32 {
    num.ilog10() + 1
}

pub fn unique<T>(v: impl Iterator<Item = T>) -> Vec<T>
where
    T: PartialEq<T> + Clone,
{
    let mut result = Vec::new();
    for elem in v {
        if !result.contains(&elem) {
            result.push(elem);
        }
    }
    result
}

pub fn whole_div(a: isize, b: isize) -> Option<isize> {
    if b == 0 || a % b != 0 {
        None
    } else {
        Some(a / b)
    }
}

#[macro_export]
macro_rules! char_elements {
    (name: $ident:ident, derive: ( $( $derives:ident ),+ ), container: $container:ident, container_derive: ( $( $container_derives:ident ),+ ), { $( $name:ident => $char:literal ),+ $(,)?}) => {
        #[derive($( $derives ),+)]
        enum $ident {
            $( $name ),+
        }

        impl ::std::fmt::Display for $ident {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    "{}",
                    match self {
                        $( Self::$name => $char ),+
                    }
                )
            }
        }

        impl ::std::convert::TryFrom<char> for $ident {
            type Error = !;

            fn try_from(value: char) -> Result<Self, Self::Error> {
                match value {
                    $( $char => Ok(Self::$name) ),+,
                    other => panic!("invalid input {other}"),
                }
            }
        }

        #[derive($( $container_derives ),+)]
        struct $container(Vec<$ident>);

    };
}
