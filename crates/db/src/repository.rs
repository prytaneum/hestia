use std::future::Future;

use common::pagination::{Page, Paginated};
use sqlx::query::Query;
use sqlx::sqlite::{SqliteArguments, SqliteRow};
use sqlx::{AssertSqlSafe, Encode, FromRow, Sqlite, SqlitePool, Type};

use crate::DbError;

pub type SqliteQuery<'q> = Query<'q, Sqlite, SqliteArguments>;

pub trait Entity: for<'r> FromRow<'r, SqliteRow> + Send + Sync + Unpin {
    type Id: for<'q> Encode<'q, Sqlite> + Type<Sqlite> + Send + Sync;

    const TABLE: &'static str;
    const PRIMARY_KEY: &'static str;
    const COLUMNS: &'static [&'static str];
    const ORDER_BY: &'static str;

    fn bind<'q>(&self, query: SqliteQuery<'q>) -> SqliteQuery<'q>;
}

pub trait Repository: Sync {
    type Entity: Entity;

    fn pool(&self) -> &SqlitePool;

    fn get(
        &self,
        id: &<Self::Entity as Entity>::Id,
    ) -> impl Future<Output = Result<Option<Self::Entity>, DbError>> + Send {
        async move {
            let sql = format!(
                "SELECT {} FROM {} WHERE {} = ?",
                columns::<Self::Entity>(),
                Self::Entity::TABLE,
                Self::Entity::PRIMARY_KEY,
            );
            Ok(sqlx::query_as(AssertSqlSafe(sql))
                .bind(id)
                .fetch_optional(self.pool())
                .await?)
        }
    }

    fn all(&self) -> impl Future<Output = Result<Vec<Self::Entity>, DbError>> + Send {
        async move {
            let sql = format!(
                "SELECT {} FROM {} ORDER BY {}",
                columns::<Self::Entity>(),
                Self::Entity::TABLE,
                Self::Entity::ORDER_BY,
            );
            Ok(sqlx::query_as(AssertSqlSafe(sql))
                .fetch_all(self.pool())
                .await?)
        }
    }

    fn list(
        &self,
        page: Page,
    ) -> impl Future<Output = Result<Paginated<Self::Entity>, DbError>> + Send {
        async move {
            let sql = format!(
                "SELECT {} FROM {} ORDER BY {} LIMIT ? OFFSET ?",
                columns::<Self::Entity>(),
                Self::Entity::TABLE,
                Self::Entity::ORDER_BY,
            );
            let items = sqlx::query_as(AssertSqlSafe(sql))
                .bind(i64::from(page.size()))
                .bind(i64::try_from(page.offset()).unwrap_or(i64::MAX))
                .fetch_all(self.pool())
                .await?;
            Ok(Paginated::new(items, page, self.count().await?))
        }
    }

    fn count(&self) -> impl Future<Output = Result<u64, DbError>> + Send {
        async move {
            let sql = format!("SELECT COUNT(*) FROM {}", Self::Entity::TABLE);
            let count: i64 = sqlx::query_scalar(AssertSqlSafe(sql))
                .fetch_one(self.pool())
                .await?;
            Ok(u64::try_from(count).unwrap_or_default())
        }
    }

    fn insert(&self, entity: &Self::Entity) -> impl Future<Output = Result<(), DbError>> + Send {
        async move {
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                Self::Entity::TABLE,
                columns::<Self::Entity>(),
                placeholders::<Self::Entity>(),
            );
            entity
                .bind(sqlx::query(AssertSqlSafe(sql)))
                .execute(self.pool())
                .await?;
            Ok(())
        }
    }

    fn update(&self, entity: &Self::Entity) -> impl Future<Output = Result<bool, DbError>> + Send {
        async move {
            let key = Self::Entity::COLUMNS
                .iter()
                .position(|column| *column == Self::Entity::PRIMARY_KEY)
                .map_or(0, |index| index + 1);
            let sql = format!(
                "UPDATE {} SET {} WHERE {} = ?{key}",
                Self::Entity::TABLE,
                numbered_assignments::<Self::Entity>(),
                Self::Entity::PRIMARY_KEY,
            );
            let result = entity
                .bind(sqlx::query(AssertSqlSafe(sql)))
                .execute(self.pool())
                .await?;
            Ok(result.rows_affected() > 0)
        }
    }

    fn upsert(&self, entity: &Self::Entity) -> impl Future<Output = Result<(), DbError>> + Send {
        async move {
            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({}) ON CONFLICT ({}) DO UPDATE SET {}",
                Self::Entity::TABLE,
                columns::<Self::Entity>(),
                placeholders::<Self::Entity>(),
                Self::Entity::PRIMARY_KEY,
                excluded_assignments::<Self::Entity>(),
            );
            entity
                .bind(sqlx::query(AssertSqlSafe(sql)))
                .execute(self.pool())
                .await?;
            Ok(())
        }
    }

    fn delete(
        &self,
        id: &<Self::Entity as Entity>::Id,
    ) -> impl Future<Output = Result<bool, DbError>> + Send {
        async move {
            let sql = format!(
                "DELETE FROM {} WHERE {} = ?",
                Self::Entity::TABLE,
                Self::Entity::PRIMARY_KEY,
            );
            let result = sqlx::query(AssertSqlSafe(sql))
                .bind(id)
                .execute(self.pool())
                .await?;
            Ok(result.rows_affected() > 0)
        }
    }
}

fn columns<E: Entity>() -> String {
    E::COLUMNS.join(", ")
}

fn placeholders<E: Entity>() -> String {
    (1..=E::COLUMNS.len())
        .map(|index| format!("?{index}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn numbered_assignments<E: Entity>() -> String {
    E::COLUMNS
        .iter()
        .enumerate()
        .filter(|(_, column)| **column != E::PRIMARY_KEY)
        .map(|(index, column)| format!("{column} = ?{}", index + 1))
        .collect::<Vec<_>>()
        .join(", ")
}

fn excluded_assignments<E: Entity>() -> String {
    E::COLUMNS
        .iter()
        .filter(|column| **column != E::PRIMARY_KEY)
        .map(|column| format!("{column} = excluded.{column}"))
        .collect::<Vec<_>>()
        .join(", ")
}
