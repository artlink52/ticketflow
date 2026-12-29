use crate::domain::value_objects::email::Email;
use crate::domain::value_objects::name::{FirstName, LastName};
use crate::domain::value_objects::password::Password;
use crate::service::errors::{ValidationError, ValidationErrors};

pub struct RegisterCommand {
    email: Email,
    password: Password,
    first_name: FirstName,
    last_name: LastName,
}

impl RegisterCommand {
    pub(crate) fn try_new(
        email: String,
        password: String,
        first_name: String,
        last_name: String,
    ) -> Result<Self, ValidationErrors> {
        let email = Email::try_from(email).map_err(ValidationError::InvalidEmail);
        let password = Password::try_from(password).map_err(ValidationError::InvalidPassword);
        let first_name = FirstName::try_from(first_name).map_err(ValidationError::InvalidFirstName);
        let last_name = LastName::try_from(last_name).map_err(ValidationError::InvalidLastName);

        match (email, password, first_name, last_name) {
            (Ok(email), Ok(password), Ok(first_name), Ok(last_name)) => Ok(Self {
                email,
                password,
                first_name,
                last_name,
            }),
            (email, password, first_name, last_name) => {
                let errors = [
                    email.err(),
                    password.err(),
                    first_name.err(),
                    last_name.err(),
                ]
                .into_iter()
                .flatten();

                Err(ValidationErrors::from_errors(errors)
                    .expect("at least one validation error must exist"))
            }
        }
    }

    pub(super) fn into_parts(self) -> (Email, Password, FirstName, LastName) {
        (self.email, self.password, self.first_name, self.last_name)
    }
}
