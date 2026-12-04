use serde::{Deserialize, Serialize};

use crate::transport::{self, Auth};

pub const TAB_AUTH: &str = "This tab";
pub const MAX_PROFILES: usize = 16;

#[derive(Deserialize, Serialize)]
pub struct Profile {
    pub name: String,
    pub origin: String,
    pub auth: Auth,
    #[serde(skip)]
    pub remembered: bool,
}

impl Profile {
    pub fn valid(&self) -> bool {
        valid_name(&self.name)
            && transport::request_origin(&self.origin).is_ok_and(|origin| origin == self.origin)
            && transport::validate_profile_auth(&self.auth).is_ok()
    }
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.trim() == name
        && !name.eq_ignore_ascii_case(TAB_AUTH)
        && !name.chars().any(char::is_control)
}
