use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UptimeError {
    EmptyInput,
    InvalidNumber { value: String },
    Overflow { value: String },
    MissingValue { flag: &'static str },
    UnknownFlag { flag: String },
    UnexpectedArgument { value: String },
    Io { message: String },
}

impl UptimeError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Io { .. } => 1,
            _ => 2,
        }
    }
}

impl fmt::Display for UptimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "input is empty"),
            Self::InvalidNumber { value } => write!(f, "invalid number: {value}"),
            Self::Overflow { value } => write!(f, "number is too large: {value}"),
            Self::MissingValue { flag } => write!(f, "missing value for {flag}"),
            Self::UnknownFlag { flag } => write!(f, "unknown flag: {flag}"),
            Self::UnexpectedArgument { value } => write!(f, "unexpected argument: {value}"),
            Self::Io { message } => write!(f, "io error: {message}"),
        }
    }
}

impl std::error::Error for UptimeError {}
