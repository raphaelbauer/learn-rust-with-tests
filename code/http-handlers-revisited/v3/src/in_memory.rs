use std::sync::Mutex;

use crate::{ServiceError, User, UserService};

/// Keeps users in memory. Fine for a demo, and it shows that the rules of
/// registering can be tested without any HTTP at all.
#[derive(Default)]
pub struct InMemoryUserService {
    users: Mutex<Vec<User>>,
}

impl UserService for InMemoryUserService {
    fn register(&self, user: User) -> Result<String, ServiceError> {
        let mut users = self
            .users
            .lock()
            .map_err(|_| ServiceError::Unavailable("the user list is broken".to_string()))?;

        if users.iter().any(|existing| existing.name == user.name) {
            return Err(ServiceError::NameTaken(user.name));
        }

        users.push(user);
        Ok(users.len().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_each_user_a_new_id() {
        // given
        let service = InMemoryUserService::default();

        // when
        let first = service.register(user("CJ"));
        let second = service.register(user("Ruth"));

        // then
        assert_eq!(first, Ok("1".to_string()));
        assert_eq!(second, Ok("2".to_string()));
    }

    #[test]
    fn refuses_a_name_that_is_taken() {
        // given
        let service = InMemoryUserService::default();
        service.register(user("CJ")).unwrap();

        // when
        let got = service.register(user("CJ"));

        // then
        assert_eq!(got, Err(ServiceError::NameTaken("CJ".to_string())));
    }

    fn user(name: &str) -> User {
        User {
            name: name.to_string(),
        }
    }
}
