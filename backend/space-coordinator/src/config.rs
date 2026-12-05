pub mod events;
pub mod metrics;
pub mod osd;
pub mod presence;
pub mod triggers;
pub mod z2m;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use chrono::TimeDelta;
use dxe_types::{SpaceId, UnitId};
use serde::Deserialize;

use crate::types::{DeviceId, EventId, PublishKey};
use crate::utils::deserializers::{
    deserialize_time_delta_seconds, deserialize_time_delta_seconds_pair,
};

#[derive(Debug, Deserialize)]
pub struct AmanoConfig {
    pub url_base: url::Url,
    pub lot_id: String,
    pub credentials: Vec<AmanoCredentialConfig>,
}

impl dxe_extern::amano::AmanoConfig for AmanoConfig {
    type Credential = AmanoCredentialConfig;

    fn url_base(&self) -> &url::Url {
        &self.url_base
    }

    fn lot_id(&self) -> &str {
        &self.lot_id
    }

    fn credentials(&self) -> &[AmanoCredentialConfig] {
        &self.credentials
    }
}

#[derive(Debug, Deserialize)]
pub struct AmanoCredentialConfig {
    pub user_id: String,
    pub hashed_password: String,
    #[serde(deserialize_with = "deserialize_time_delta_seconds_pair")]
    pub time_offset: (TimeDelta, TimeDelta),
}

impl dxe_extern::amano::AmanoCredential for AmanoCredentialConfig {
    fn user_id(&self) -> &str {
        &self.user_id
    }

    fn hashed_password(&self) -> &str {
        &self.hashed_password
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CarparkExemptionBackend {
    Amano,
}

#[derive(Debug, Deserialize)]
pub struct CarparkExemptionConfig {
    pub backend: CarparkExemptionBackend,
    pub amano: Option<AmanoConfig>,
}

#[derive(Debug, Deserialize)]
pub struct MqttConfig {
    pub endpoint_name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

#[derive(Clone, Deserialize, Debug)]
#[serde(rename_all = "snake_case", tag = "backend")]
pub enum NotificationBackend {
    Ntfy(NtfyConfig),
}

#[derive(Clone, Deserialize, Debug)]
pub struct NtfyConfig {
    token: Option<String>,
    channels: HashMap<String, String>,
}

impl dxe_extern::ntfy::NtfyConfig for NtfyConfig {
    fn access_token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    fn channel(&self, channel: dxe_extern::ntfy::Channel) -> &str {
        match channel {
            dxe_extern::ntfy::Channel::General => self.channels.get("general").unwrap(),
            dxe_extern::ntfy::Channel::Important => self.channels.get("important").unwrap(),
            dxe_extern::ntfy::Channel::Minor => self.channels.get("minor").unwrap(),
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPriority {
    High,
    #[default]
    Default,
    Low,
}

#[derive(Clone, Deserialize, Debug)]
pub struct NotificationAlert {
    pub event_ids: HashSet<EventId>,
    pub message: String,
    pub priority: NotificationPriority,
}

#[derive(Deserialize, Clone, Debug)]
pub struct NotificationConfig {
    #[serde(flatten)]
    pub backend: NotificationBackend,
    pub alerts: Vec<NotificationAlert>,
}

#[derive(Deserialize, Debug)]
pub struct GoogleDriveConfig {
    pub parent: String,
}

impl dxe_extern::google_cloud::drive::GoogleDriveConfig for GoogleDriveConfig {
    fn parent(&self) -> &str {
        &self.parent
    }
}

#[derive(Deserialize, Debug)]
pub struct GoogleApiConfig {
    pub service_account_path: PathBuf,
    pub drive: GoogleDriveConfig,
}

impl dxe_extern::google_cloud::GoogleCloudAuthConfig for GoogleApiConfig {
    fn service_account_path(&self) -> &PathBuf {
        &self.service_account_path
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct AudioRecorderSoundMeterInteropConfig {
    pub device_id: DeviceId,
    pub sound_level_threshold: f64,
    // To be filled later
    #[serde(skip)]
    pub publish_key: Option<PublishKey>,
}

impl AudioRecorderSoundMeterInteropConfig {
    pub fn populate<'a>(
        &mut self,
        sound_meter_configs: impl Iterator<Item = &'a SoundMeterConfig>,
    ) -> Result<(), Error> {
        for config in sound_meter_configs {
            if config.id == self.device_id {
                self.publish_key = Some(config.publish_key.clone());
                return Ok(());
            }
        }

        Err(Error::SoundMeterConfig(self.device_id.clone()))
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct AudioRecorderConfig {
    pub pw_record_bin: PathBuf,
    pub lame_bin: PathBuf,
    pub target_device: String,
    pub mp3_bitrate: i32,
    pub sampling_rate: i32,
    pub path_prefix: PathBuf,
    pub sound_meter: Option<AudioRecorderSoundMeterInteropConfig>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum SoundMeterDevice {
    Tasi653b { serial_number: Option<String> },
}

#[derive(Deserialize, Clone, Debug)]
pub struct SoundMeterConfig {
    pub id: DeviceId,
    #[serde(flatten)]
    pub device: SoundMeterDevice,
    pub publish_key: PublishKey,
    #[serde(default)]
    pub export: bool,
}

#[derive(Deserialize, Debug)]
pub struct InfluxDbConfig {
    pub url: url::Url,
    pub org: String,
    pub bucket: String,
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub space_id: SpaceId,
    pub url_base: url::Url,
    #[serde(
        rename = "request_expires_in_secs",
        deserialize_with = "deserialize_time_delta_seconds"
    )]
    pub request_expires_in: TimeDelta,
    pub private_key: Vec<u8>,
    pub mqtt: MqttConfig,
    pub notifications: NotificationConfig,
    pub carpark_exemption: Option<CarparkExemptionConfig>,
    pub presence_monitor: presence::Config,
    pub google_apis: GoogleApiConfig,
    pub audio_recorder: HashMap<UnitId, AudioRecorderConfig>,
    pub z2m: z2m::Config,
    #[serde(default)]
    pub sound_meters: Vec<SoundMeterConfig>,
    pub metrics: Vec<metrics::Metric>,
    pub osd: osd::Config,
    pub events: events::Config,
    pub triggers: Vec<triggers::Trigger>,
    pub influxdb: InfluxDbConfig,
}

impl Config {
    pub fn validate(mut self) -> Result<Self, Error> {
        for audio_recorder in self.audio_recorder.values_mut() {
            if let Some(sound_meter) = &mut audio_recorder.sound_meter {
                sound_meter.populate(self.sound_meters.iter())?;
            }
        }

        Ok(self)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Sound meter {0} not found.")]
    SoundMeterConfig(DeviceId),
}
