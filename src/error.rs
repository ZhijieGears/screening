use std::fmt;

/// Why a list could not be read or a question not be asked. [`Error::code`] is what programs go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// None of the lists known here.
    UnknownFormat,
    /// It breaks off, or is not what it should be: at about which byte. **Go on with the list you had.**
    Damaged(usize),
    /// The list says how many are on it, and fewer or more are: how many it says, how many there are.
    Incomplete(usize, usize),
    /// More than the limit: of what.
    TooLarge(&'static str),
    /// Something in a question that cannot be: which field.
    BadInput(&'static str),
}

impl Error {
    /// What it is called: never changes once published.
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownFormat => "unknown_format",
            Self::Damaged(_) => "damaged",
            Self::Incomplete(..) => "incomplete",
            Self::TooLarge(_) => "too_large",
            Self::BadInput(_) => "bad_input",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())?;
        match self {
            Self::UnknownFormat => Ok(()),
            Self::Damaged(at) => write!(f, ": at byte {at}"),
            Self::Incomplete(said, found) => write!(f, ": {said} said, {found} found"),
            Self::TooLarge(what) | Self::BadInput(what) => write!(f, ": {what}"),
        }
    }
}

impl std::error::Error for Error {}
