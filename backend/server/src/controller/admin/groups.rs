use actix_web::web;
use dxe_data::pagination::Cursor;
use dxe_data::queries::identity::get_all_groups_associated_with_members;
use sqlx::SqlitePool;

use crate::config::TimeZoneConfig;
use crate::middleware::datetime_injector::Now;
use crate::models::entities::GroupWithUsers;
use crate::models::handlers::admin::{GetGroupsResponse, PageQuery};
use crate::models::{Error, IntoView};
use crate::utils::pagination::PageRequest;

const DEFAULT_LIMIT: i64 = 30;

pub async fn get(
    now: Now,
    query: web::Query<PageQuery>,
    database: web::Data<SqlitePool>,
    timezone_config: web::Data<TimeZoneConfig>,
) -> Result<web::Json<GetGroupsResponse>, Error> {
    let request = PageRequest::parse(
        query.after.as_deref(),
        query.before.as_deref(),
        query.limit,
        DEFAULT_LIMIT,
    )?;

    let mut connection = database.acquire().await?;

    let groups = get_all_groups_associated_with_members(
        &mut connection,
        &now,
        &request.cursor,
        request.fetch_limit(),
    )
    .await?;
    let page = request.finish(groups, |(group, _)| Cursor {
        time: group.created_at,
        id: group.id,
    });

    Ok(web::Json(GetGroupsResponse {
        groups: page
            .items
            .into_iter()
            .map(|v| GroupWithUsers::convert(v, &timezone_config, &now))
            .collect::<Result<_, _>>()?,
        prev_cursor: page.prev_cursor,
        next_cursor: page.next_cursor,
    }))
}
