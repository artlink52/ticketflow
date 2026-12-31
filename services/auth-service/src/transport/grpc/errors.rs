use crate::domain::errors::EmailError;
use crate::service::errors::{AuthError, ValidationError, ValidationErrors};
use tonic::{Code, Status};
use tonic_types::{ErrorDetails, StatusExt};

impl From<AuthError> for Status {
    fn from(err: AuthError) -> Self {
        match err {
            AuthError::EmailAlreadyExists(_) => Status::already_exists("Email already registered"),

            AuthError::ServiceUnavailable(_) => {
                Status::unavailable("Service temporarily unavailable")
            }

            AuthError::HashingFailed(_)
            | AuthError::Internal(_)
            | AuthError::TokenIssueFailed(_)
            | AuthError::RefreshTokenFailed(_) => Status::internal("Internal server error"),
        }
    }
}

impl From<ValidationErrors> for Status {
    fn from(errors: ValidationErrors) -> Self {
        let mut details = ErrorDetails::new();

        for error in errors {
            let (field, description) = validation_violation(error);
            details.add_bad_request_violation(field, description);
        }

        Status::with_error_details(Code::InvalidArgument, "Validation failed", details)
    }
}

fn validation_violation(error: ValidationError) -> (&'static str, String) {
    match error {
        ValidationError::InvalidEmail(err) => {
            let description = match err {
                EmailError::Empty => "Email cannot be empty",
                EmailError::InvalidFormat(_) => "Invalid email format",
            };

            ("email", description.to_owned())
        }
        ValidationError::InvalidPassword(err) => ("password", err.to_string()),
        ValidationError::InvalidFirstName(err) => ("first_name", err.to_string()),
        ValidationError::InvalidLastName(err) => ("last_name", err.to_string()),
    }
}
