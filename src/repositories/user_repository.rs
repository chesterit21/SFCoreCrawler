use crate::models::{
    self,
    user::{User, UserForm},
};
use sqlx::PgPool;

pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    // Constructor
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // 1. GET ALL: Ambil semua user
    pub async fn find_all(&self) -> Result<Vec<models::user::User>, sqlx::Error> {
        sqlx::query_as::<_, models::user::User>("SELECT * FROM users ORDER BY id ASC")
            .fetch_all(&self.pool)
            .await
    }

    // 2. FIND BY ID: Ambil satu user
    pub async fn find_by_id(&self, id: i32) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await
    }

    // 3. CREATE: Tambah user baru
    pub async fn create(&self, form: &UserForm) -> Result<User, sqlx::Error> {
        // Kita gunakan RETURNING * agar langsung dapat data yang baru diinsert (termasuk ID otomatis)
        sqlx::query_as::<_, User>(
            "INSERT INTO users (username, password, email, phone) 
             VALUES ($1, $2, $3, $4) 
             RETURNING *",
        )
        .bind(&form.username)
        .bind(&form.password) // Nanti di real app, ini harus di-hash dulu!
        .bind(&form.email)
        .bind(&form.phone)
        .fetch_one(&self.pool)
        .await
    }

    // 4. UPDATE: Ubah data user
    pub async fn update(&self, id: i32, form: &UserForm) -> Result<User, sqlx::Error> {
        sqlx::query_as::<_, User>(
            "UPDATE users SET username = $1, password = $2, email = $3, phone = $4, updated_at = NOW() 
             WHERE id = $5 
             RETURNING *"
        )
        .bind(&form.username)
        .bind(&form.password)
        .bind(&form.email)
        .bind(&form.phone)
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    // 5. DELETE: Hapus user
    pub async fn delete(&self, id: i32) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
