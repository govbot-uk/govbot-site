use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Feed {
    pub id: Option<i32>,
    pub name: String,
    pub uri: String,
}

impl Feed {
    pub fn new(id: Option<i32>, name: String, uri: String) -> Self {
        Self { id, name, uri }
    }
}
