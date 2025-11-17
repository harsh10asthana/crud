use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::FromRow;

#[derive(Debug, Deserialize)]
pub struct CreateClient{
    pub name:String,
    pub profession:String,
    pub age:i32,
}

#[derive(Deserialize, Debug)]
pub struct UpdateClient{
    pub name: Option<String>,
    pub profession: Option<String>,
    pub age: Option<i32>,
}

#[derive(Serialize, Debug, FromRow)]
pub struct ClientResponse{
    pub id:Uuid,
    pub name:String,
    pub profession:String,
    pub age:i32,
}