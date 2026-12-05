use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use dxe_s2s_shared::entities::BookingWithUsers;
use dxe_s2s_shared::handlers::GetAdhocParkingsResponse;
use dxe_types::{BookingId, UnitId};
use parking_lot::Mutex;
use tokio_task_scheduler::{Task, TaskBuilder};

use crate::client::DxeClient;
use crate::config::NotificationPriority;
use crate::services::carpark_exemption::CarparkExemptionService;
use crate::services::notification::NotificationService;
use crate::tasks::osd_controller::OsdController;
use crate::tasks::osd_controller::topics::ParkingStates;
use crate::tasks::osd_controller::types::ParkingState;
use crate::tasks::unit_fetcher::UnitsState;

#[derive(Debug, PartialEq, Eq, Hash)]
struct ParkingEntry {
    unit_id: Option<UnitId>,
    customer_name: String,
    user_name: String,
    license_plate_number: String,
    time_from: DateTime<Utc>,
    time_to: DateTime<Utc>,
}

pub struct CarparkExempter {
    client: DxeClient,
    service: CarparkExemptionService,
    notification_service: NotificationService,
    osd_controller: Arc<OsdController>,

    units_state: UnitsState,
    current_bookings: Arc<Mutex<HashMap<BookingId, BookingWithUsers>>>,
}

impl CarparkExempter {
    pub fn new(
        client: DxeClient,
        service: CarparkExemptionService,
        osd_controller: Arc<OsdController>,
        notification_service: NotificationService,
        units_state: UnitsState,
        current_bookings: Arc<Mutex<HashMap<BookingId, BookingWithUsers>>>,
    ) -> Self {
        Self {
            client,
            service,
            notification_service,
            osd_controller,

            units_state,
            current_bookings,
        }
    }

    async fn update(self: Arc<Self>) {
        let mut entries = HashSet::new();

        match self
            .client
            .get::<GetAdhocParkingsResponse>("/adhoc-parkings", None)
            .await
        {
            Ok(parkings) => {
                for parking in parkings.parkings {
                    entries.insert(ParkingEntry {
                        unit_id: None,
                        customer_name: String::new(),
                        user_name: String::new(),
                        license_plate_number: parking.license_plate_number,
                        time_from: parking.time_from.to_utc(),
                        time_to: parking.time_to.to_utc(),
                    });
                }
            }
            Err(e) => {
                log::warn!("Could not fetch adhoc parking information: {e}");
            }
        }

        for booking in self.current_bookings.lock().values() {
            for user in booking.users.iter() {
                if let Some(license_plate_number) = &user.license_plate_number
                    && !license_plate_number.is_empty()
                {
                    entries.insert(ParkingEntry {
                        unit_id: Some(booking.booking.unit_id.clone()),
                        customer_name: booking.booking.customer_name.clone(),
                        user_name: user.name.clone(),
                        license_plate_number: license_plate_number.clone(),
                        time_from: booking.booking.date_start.to_utc(),
                        time_to: booking.booking.date_end.to_utc(),
                    });
                }
            }
        }

        let now = Utc::now();
        let mut parking_results = HashMap::new();

        for entry in entries {
            let ParkingEntry {
                unit_id,
                customer_name,
                user_name,
                license_plate_number,
                time_from,
                time_to,
            } = entry;
            let is_current_booking = now >= time_from && time_to > now;

            let outcome = self
                .service
                .exempt(&license_plate_number, time_from, time_to, now)
                .await;

            if let Some(unit_id) = unit_id
                && let Some(entry_date) = outcome.entry_date
                && is_current_booking
            {
                parking_results
                    .entry(unit_id)
                    .or_insert_with(Vec::new)
                    .push(ParkingState {
                        license_plate_number: license_plate_number.clone(),
                        user_name: user_name.clone(),
                        entry_date,
                        exempted: true,
                        fuzzy: outcome.fuzzy.clone(),
                    });
            }

            for credential in outcome.applied {
                self.notification_service
                    .notify(
                        NotificationPriority::Low,
                        format!(
                            "Car parking exempted sucessfully for user {user_name} ({customer_name}) with {credential}{}",
                            if let Some(fuzzy) = &outcome.fuzzy {
                                format!(" (recognized as {fuzzy})")
                            } else {
                                Default::default()
                            }
                        ),
                    )
                    .await
                    .unwrap_or_else(|e| {
                        log::error!(
                            "Could not send notification while processing parking exemption: {e}"
                        )
                    });
            }

            for (credential, e) in outcome.errors {
                self.notification_service
                    .notify(
                        NotificationPriority::Low,
                        format!("Car parking exemption error ({credential}): {e}"),
                    )
                    .await
                    .unwrap_or_else(|e| {
                        log::error!(
                            "Could not send notification while processing parking exemption: {e}"
                        )
                    });
            }
        }

        if parking_results.is_empty() {
            for unit_id in self.units_state.get() {
                let _ = self
                    .osd_controller
                    .publish(&ParkingStates {
                        unit_id,
                        states: vec![],
                    })
                    .await;
            }
        }

        for (unit_id, mut states) in parking_results.into_iter() {
            states.sort_by(|a, b| a.user_name.cmp(&b.user_name));
            let parking_states = ParkingStates {
                unit_id: unit_id.clone(),
                states,
            };

            if let Err(e) = self.osd_controller.publish(&parking_states).await {
                log::warn!("Could not publish parking state to OSD: {e}");
            }
        }
    }

    pub fn task(self) -> (Arc<Self>, Task) {
        let arc_self = Arc::new(self);

        (
            arc_self.clone(),
            TaskBuilder::new("carpark_exempter", move || {
                let arc_self = arc_self.clone();
                tokio::task::spawn(async move {
                    arc_self.update().await;
                });

                Ok(())
            })
            .every_minutes(10)
            .build(),
        )
    }
}
