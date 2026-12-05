use chrono::{DateTime, TimeDelta, Utc};
use dxe_extern::amano::{AmanoClient, CarParkExemptionResult};

use crate::config::CarparkExemptionConfig;

pub enum CarparkExemptionService {
    Amano {
        client: AmanoClient,
        time_offsets: Vec<(TimeDelta, TimeDelta)>,
    },
}

#[derive(Debug, Default)]
pub struct ExemptionOutcome {
    pub applied: Vec<String>,
    pub errors: Vec<(String, Error)>,
    pub entry_date: Option<DateTime<Utc>>,
    pub fuzzy: Option<String>,
}

impl CarparkExemptionService {
    pub fn new(config: &CarparkExemptionConfig) -> Self {
        match config.backend {
            crate::config::CarparkExemptionBackend::Amano => {
                let amano = config.amano.as_ref().expect("amano config");
                Self::Amano {
                    client: AmanoClient::new(amano),
                    time_offsets: amano
                        .credentials
                        .iter()
                        .map(|credential| credential.time_offset)
                        .collect(),
                }
            }
        }
    }

    pub async fn exempt(
        &self,
        license_plate_number: &str,
        time_from: DateTime<Utc>,
        time_to: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> ExemptionOutcome {
        let mut outcome = ExemptionOutcome::default();

        match self {
            Self::Amano {
                client,
                time_offsets,
            } => {
                for (index, (start_offset, end_offset)) in time_offsets.iter().enumerate() {
                    if now < time_from + *start_offset || now >= time_to + *end_offset {
                        continue;
                    }

                    let user_id = client.user_id(index).unwrap_or_default().to_owned();

                    match client.exempt(index, license_plate_number).await {
                        Ok(CarParkExemptionResult::Success { entry_date, fuzzy }) => {
                            log::info!(
                                "Parking exemption for {license_plate_number} applied successfully with {user_id}"
                            );
                            outcome.entry_date = Some(entry_date);
                            outcome.fuzzy = fuzzy;
                            outcome.applied.push(user_id);
                        }
                        Ok(CarParkExemptionResult::AlreadyApplied { entry_date, fuzzy }) => {
                            outcome.entry_date = Some(entry_date);
                            outcome.fuzzy = fuzzy;
                        }
                        Ok(CarParkExemptionResult::NotFound) => {
                            break;
                        }
                        Err(e) => {
                            outcome.errors.push((user_id, e.into()));
                        }
                    }
                }
            }
        }

        outcome
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Amano(#[from] dxe_extern::amano::Error),
}
