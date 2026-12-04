mod converters;

use chrono::{DateTime, FixedOffset};
use dxe_types::{
    AdHocPaymentId, AdhocParkingId, AdhocReservationId, BookingAttachmentId, BookingId,
    ForeignPaymentId, GroupId, SpaceId, TelemetryType, UnitId, UserId,
};
use serde::Serialize;

pub use converters::IntoView;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: UserId,
    pub name: String,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfUser {
    pub id: UserId,
    pub name: String,
    pub license_plate_number: Option<String>,
    pub created_at: DateTime<FixedOffset>,

    pub is_administrator: bool,

    // Payment information
    pub depositor_name: Option<String>,
    pub refund_account: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: GroupId,
    pub name: String,
    pub owner_id: UserId,
    pub is_open: bool,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupWithUsers {
    pub id: GroupId,
    pub name: String,
    pub owner_id: UserId,
    pub is_open: bool,
    pub created_at: DateTime<FixedOffset>,
    pub users: Vec<User>,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Identity {
    User(User),
    Group(Group),
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BookingStatus {
    Pending,
    Confirmed,
    Overdue,
    Canceled,
    Buffered,
    InProgress,
    Complete,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProductType {
    Booking,
    BookingAmendment,
    #[serde(rename = "ADHOC_PAYMENT")]
    AdHocPayment,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdHocPaymentStatus {
    Pending,
    Paid,
    Canceled,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdHocPayment {
    pub id: AdHocPaymentId,
    pub recipient: Identity,
    pub price: i64,
    pub note: String,
    pub status: AdHocPaymentStatus,
    pub created_at: DateTime<FixedOffset>,
    pub paid_at: Option<DateTime<FixedOffset>>,
    pub canceled_at: Option<DateTime<FixedOffset>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdHocPaymentWithUrl {
    #[serde(flatten)]
    pub payment: AdHocPayment,
    pub url: url::Url,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Booking {
    pub id: BookingId,
    pub unit_id: UnitId,
    pub holder: User,
    pub customer: Identity,
    pub booking_start: DateTime<FixedOffset>,
    pub booking_end: DateTime<FixedOffset>,
    pub booking_hours: i64,
    pub created_at: DateTime<FixedOffset>,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
    pub is_confirmed: bool,
    pub canceled_at: Option<DateTime<FixedOffset>>,
    pub is_canceled: bool,
    pub status: BookingStatus,
    pub attachments: Vec<BookingAttachment>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingAttachment {
    pub id: BookingAttachmentId,
    pub name: String,
    pub category: String,
    pub price: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CashTransaction {
    pub depositor_name: String,
    pub price: i64,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
    pub refund_price: Option<i64>,
    pub refund_account: Option<String>,
    pub refunded_at: Option<DateTime<FixedOffset>>,
    pub is_refund_requested: bool,
    pub is_refunded: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TossPaymentsTransaction {
    pub price: i64,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
    pub refund_price: Option<i64>,
    pub refunded_at: Option<DateTime<FixedOffset>>,
    pub is_refunded: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TossPaymentsTransactionKind {
    Booking,
    Amendment,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TossPaymentsTransactionRecord {
    pub id: ForeignPaymentId,
    pub kind: TossPaymentsTransactionKind,
    pub payment_key: Option<String>,
    pub price: i64,
    pub created_at: DateTime<FixedOffset>,
    pub confirmed_at: Option<DateTime<FixedOffset>>,
    pub refund_price: Option<i64>,
    pub refunded_at: Option<DateTime<FixedOffset>>,
}

impl TossPaymentsTransactionRecord {
    pub fn new(
        entity: dxe_data::entities::TossPaymentsTransaction,
        kind: TossPaymentsTransactionKind,
        timezone: &crate::config::TimeZoneConfig,
    ) -> Self {
        Self {
            id: entity.id,
            kind,
            payment_key: entity.payment_key,
            price: entity.price,
            created_at: timezone.convert(entity.created_at),
            confirmed_at: entity.confirmed_at.map(|v| timezone.convert(v)),
            refund_price: entity.refund_price,
            refunded_at: entity.refunded_at.map(|v| timezone.convert(v)),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Transaction {
    Cash(CashTransaction),
    TossPayments(TossPaymentsTransaction),
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdhocReservation {
    pub id: AdhocReservationId,
    pub holder: User,
    pub customer: Identity,
    pub reservation_start: DateTime<FixedOffset>,
    pub reservation_end: DateTime<FixedOffset>,
    pub reserved_hours: i64,
    pub deleted_at: Option<DateTime<FixedOffset>>,
    pub remark: Option<String>,
    pub attachment_ids: Vec<BookingAttachmentId>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OccupiedSlot {
    pub masked_name: String,
    pub booking_date: DateTime<FixedOffset>,
    pub booking_hours: i64,
    pub confirmed: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookingWithPayments {
    pub booking: Booking,
    pub transaction: Option<Transaction>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioRecording {
    pub booking_id: BookingId,
    pub url: url::Url,
    pub created_at: DateTime<FixedOffset>,
    pub expires_in: Option<DateTime<FixedOffset>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdhocParking {
    pub id: AdhocParkingId,
    pub space_id: SpaceId,
    pub time_from: DateTime<FixedOffset>,
    pub time_to: DateTime<FixedOffset>,
    pub license_plate_number: String,
    pub created_at: DateTime<FixedOffset>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryEntry {
    pub r#type: TelemetryType,
}
