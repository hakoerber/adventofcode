use std::fmt::Display;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    Int(u64),
    String(String),
}

impl Display for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Int(u) => write!(f, "{u}"),
            Self::String(s) => write!(f, "{s}"),
        }
    }
}

impl From<u64> for Output {
    fn from(value: u64) -> Self {
        Self::Int(value)
    }
}

impl From<String> for Output {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}
