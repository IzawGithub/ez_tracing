//! Give access to the [`BasicAuth`] struct.

use std::collections::HashMap;

use base64::prelude::*;
use secrecy::{ExposeSecret as _, SecretString};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize, Serializer};

use super::{TAuthHeader, TAuthentication};

#[derive(Clone, Debug)]
#[cfg_attr(feature = "bon", derive(bon::Builder))]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
pub struct BasicAuth {
    #[cfg_attr(feature = "bon", builder(into))]
    pub login: String,
    #[cfg_attr(feature = "bon", builder(into))]
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_secret"))]
    pub password: SecretString,
}

#[cfg(feature = "serde")]
fn serialize_secret<S: Serializer>(
    secret: &SecretString,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&format!("{secret:?}"))
}

#[cfg_attr(feature = "serde", typetag::serde)]
impl TAuthentication for BasicAuth {
    #[inline]
    fn auth(&self) -> String {
        format!(
            "Basic {}",
            BASE64_STANDARD.encode(format!("{}:{}", self.login, self.password.expose_secret()))
        )
    }
}

#[cfg_attr(feature = "serde", typetag::serde)]
impl TAuthHeader for BasicAuth {
    #[inline]
    fn header(&self) -> HashMap<String, String> {
        HashMap::from([("Authorization".to_owned(), self.auth())])
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #[cfg(feature = "serde")]
    use serde_json::{Error as JsonError, json};

    use super::*;
    use crate::testing::constants::STR_TEST;

    #[test]
    fn basic_auth() {
        let basic_auth = BasicAuth {
            login: STR_TEST.to_owned(),
            password: SecretString::new(STR_TEST.into()),
        };

        insta::assert_snapshot!(basic_auth.auth(), @"Basic MHhERUFEQkVFRjoweERFQURCRUVG");
        insta::assert_debug_snapshot!(basic_auth.header(), @r#"
        {
            "Authorization": "Basic MHhERUFEQkVFRjoweERFQURCRUVG",
        }
        "#);
    }
    #[cfg(feature = "serde")]
    #[test]
    #[snafu::report]
    fn serde() -> Result<(), JsonError> {
        let actual: BasicAuth = serde_json::from_value(json!({
            "login": STR_TEST,
            "password": STR_TEST
        }))?;

        insta::assert_debug_snapshot!(actual, @r#"
        BasicAuth {
            login: "0xDEADBEEF",
            password: SecretBox<str>([REDACTED]),
        }
        "#);
        insta::assert_json_snapshot!(actual, @r#"
        {
          "login": "0xDEADBEEF",
          "password": "SecretBox<str>([REDACTED])"
        }
        "#);

        Ok(())
    }

    #[cfg(feature = "serde")]
    #[test]
    fn typetag() {
        let basic_auth = BasicAuth {
            login: STR_TEST.to_owned(),
            password: SecretString::new(STR_TEST.into()),
        };
        let actual_auth = Box::new(basic_auth.clone()) as Box<dyn TAuthentication>;
        let actual_header = Box::new(basic_auth) as Box<dyn TAuthHeader>;

        insta::assert_json_snapshot!(actual_auth, @r#"
        {
          "BasicAuth": {
            "login": "0xDEADBEEF",
            "password": "SecretBox<str>([REDACTED])"
          }
        }
        "#);
        insta::assert_json_snapshot!(actual_header, @r#"
        {
          "BasicAuth": {
            "login": "0xDEADBEEF",
            "password": "SecretBox<str>([REDACTED])"
          }
        }
        "#);
    }
}
