#[cfg(feature = "telemetry-auth")]
pub mod basic_auth;

use core::fmt::Debug;
use std::collections::HashMap;

use dyn_clone::DynClone;

#[cfg_attr(feature = "serde", typetag::serde)]
pub trait TAuthentication: Debug + DynClone {
    #[must_use]
    fn auth(&self) -> String;
}

#[cfg_attr(feature = "serde", typetag::serde)]
pub trait TAuthHeader: TAuthentication + Debug + DynClone {
    #[must_use]
    fn header(&self) -> HashMap<String, String>;
}

dyn_clone::clone_trait_object!(TAuthentication);
dyn_clone::clone_trait_object!(TAuthHeader);
