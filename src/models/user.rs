use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// Struct ini mewakili satu baris di tabel users
// #[derive(FromRow)] -> Otomatis mapping kolom DB ke field struct
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    // Password sebaiknya tidak dikirim ke JSON response (skip_serializing),
    // tapi untuk latihan ini kita tampilkan dulu biar paham.
    pub password: String,
    pub email: Option<String>, // Option artinya boleh NULL di database
    pub phone: Option<String>,
    pub is_active: bool,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

// Struct khusus untuk data yang dikirim dari Form (saat Create/Update)
// Kita pisahkan supaya id dan timestamp tidak diisi manual oleh user
#[derive(Debug, Deserialize)]
pub struct UserForm {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
    pub phone: Option<String>,
}
