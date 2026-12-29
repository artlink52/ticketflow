use crate::domain::errors::NameError;

const MAX_NAME_CHARS: usize = 100;
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FirstName(String);

impl FirstName {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for FirstName {
    type Error = NameError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        validate_name(&raw).map(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LastName(String);

impl LastName {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for LastName {
    type Error = NameError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        validate_name(&raw).map(Self)
    }
}

fn validate_name(raw: &str) -> Result<String, NameError> {
    let trimmed = raw.trim();

    if trimmed.is_empty() {
        return Err(NameError::Empty);
    }

    if trimmed.chars().any(char::is_control) {
        return Err(NameError::InvalidCharacters);
    }

    if trimmed.chars().count() > MAX_NAME_CHARS {
        return Err(NameError::TooLong {
            max: MAX_NAME_CHARS,
        });
    }

    Ok(trimmed.to_owned())
}
