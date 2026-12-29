use crate::domain::errors::EmailError;
use email_address::{EmailAddress, Options};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl TryFrom<String> for Email {
    type Error = EmailError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let normalized = value.trim().to_lowercase();

        if normalized.is_empty() {
            return Err(EmailError::Empty);
        }
        let options = Options::default().without_display_text();
        let parsed = EmailAddress::parse_with_options(&normalized, options)?;

        Ok(Self(parsed.as_str().to_owned()))
    }
}

impl Email {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}
