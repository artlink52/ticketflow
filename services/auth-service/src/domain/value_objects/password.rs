use crate::domain::errors::PasswordError;

const MIN_PASSWORD_CHARS: usize = 8;
const MAX_PASSWORD_CHARS: usize = 128;
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Password(String);

impl std::fmt::Debug for Password {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Password([REDACTED])")
    }
}

impl TryFrom<String> for Password {
    type Error = PasswordError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let char_count = value.chars().count();

        if value.is_empty() {
            return Err(PasswordError::Empty);
        }

        if char_count < MIN_PASSWORD_CHARS {
            return Err(PasswordError::TooShort {
                min: MIN_PASSWORD_CHARS,
            });
        }

        if char_count > MAX_PASSWORD_CHARS {
            return Err(PasswordError::TooLong {
                max: MAX_PASSWORD_CHARS,
            });
        }

        Ok(Self(value))
    }
}

impl Password {
    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}
