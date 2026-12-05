use actix_web::web;
use dxe_data::pagination::Cursor;
use dxe_data::queries::user::get_users;
use sqlx::SqlitePool;

use crate::config::TimeZoneConfig;
use crate::middleware::datetime_injector::Now;
use crate::models::entities::SelfUser;
use crate::models::handlers::admin::{GetUsersResponse, PageQuery};
use crate::models::{Error, IntoView};
use crate::utils::pagination::PageRequest;

const DEFAULT_LIMIT: i64 = 50;

pub async fn get(
    now: Now,
    query: web::Query<PageQuery>,
    database: web::Data<SqlitePool>,
    timezone_config: web::Data<TimeZoneConfig>,
) -> Result<web::Json<GetUsersResponse>, Error> {
    let request = PageRequest::parse(
        query.after.as_deref(),
        query.before.as_deref(),
        query.limit,
        DEFAULT_LIMIT,
    )?;

    let mut connection = database.acquire().await?;

    let users = get_users(&mut connection, &request.cursor, request.fetch_limit()).await?;
    let page = request.finish(users, |v| Cursor {
        time: v.created_at,
        id: v.id,
    });

    Ok(web::Json(GetUsersResponse {
        users: page
            .items
            .into_iter()
            .map(|v| SelfUser::convert(v, &timezone_config, &now))
            .collect::<Result<_, _>>()?,
        prev_cursor: page.prev_cursor,
        next_cursor: page.next_cursor,
    }))
}
