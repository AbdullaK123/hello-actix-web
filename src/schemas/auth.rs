use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Claims {
    sub: String,
    exp: usize,
    iat: usize
}