//! The gRPC service Akri's Agent calls: "what devices can you see?"

use crate::{fetch, td};
use akri_discovery_utils::discovery::{
    DiscoverStream,
    discovery_handler::{DISCOVERED_DEVICES_CHANNEL_CAPACITY, deserialize_discovery_details},
    v0::{Device, DiscoverRequest, DiscoverResponse, discovery_handler_server::DiscoveryHandler},
};
use async_trait::async_trait;
use log::{info, warn};
use serde::Deserialize;
use std::{collections::HashMap, time::Duration};
use tokio::sync::mpsc;
use tonic::{Request, Response, Status};

/// `discoveryDetails` in the Akri Configuration, written as YAML.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WotDiscoveryDetails {
    /// URLs of Thing Descriptions, usually ending in `/.well-known/wot`.
    pub things: Vec<String>,
    #[serde(default = "default_poll_interval")]
    pub poll_interval_seconds: u64,
}

fn default_poll_interval() -> u64 {
    10
}

pub struct WotDiscoveryHandler {
    register_sender: mpsc::Sender<()>,
}

impl WotDiscoveryHandler {
    pub fn new(register_sender: mpsc::Sender<()>) -> Self {
        Self { register_sender }
    }
}

#[async_trait]
impl DiscoveryHandler for WotDiscoveryHandler {
    type DiscoverStream = DiscoverStream;

    async fn discover(
        &self,
        request: Request<DiscoverRequest>,
    ) -> Result<Response<Self::DiscoverStream>, Status> {
        let details: WotDiscoveryDetails =
            deserialize_discovery_details(&request.get_ref().discovery_details)
                .map_err(|e| Status::invalid_argument(e.to_string()))?;
        if details.poll_interval_seconds == 0 {
            return Err(Status::invalid_argument(
                "pollIntervalSeconds must be at least 1",
            ));
        }
        let client = fetch::client().map_err(|e| Status::internal(e.to_string()))?;
        info!("discover: checking {} Thing URLs", details.things.len());

        let (sender, receiver) = mpsc::channel(DISCOVERED_DEVICES_CHANNEL_CAPACITY);
        let register_sender = self.register_sender.clone();
        tokio::spawn(async move {
            let mut ticks =
                tokio::time::interval(Duration::from_secs(details.poll_interval_seconds));
            let mut last_sent: Option<Vec<Device>> = None;
            loop {
                tokio::select! {
                    _ = sender.closed() => break,
                    _ = ticks.tick() => {}
                }
                // Milestone 3 replaces this with the tracker. For now a Thing that
                // fails one check is dropped straight away.
                let devices = find_devices(&client, &details.things).await;
                if last_sent.as_ref() != Some(&devices) {
                    info!("discover: {} Things online", devices.len());
                    let response = DiscoverResponse {
                        devices: devices.clone(),
                    };
                    if sender.send(Ok(response)).await.is_err() {
                        break;
                    }
                    last_sent = Some(devices);
                }
            }
            // The Agent hung up, so ask to be registered again.
            warn!("discover: Agent closed the connection, registering again");
            let _ = register_sender.send(()).await;
        });
        Ok(Response::new(DiscoverStream::new(receiver)))
    }
}

async fn find_devices(client: &reqwest::Client, urls: &[String]) -> Vec<Device> {
    let mut devices = Vec::new();
    for url in urls {
        let text = match fetch::fetch_text(client, url).await {
            Ok(text) => text,
            Err(e) => {
                warn!("{url}: could not read: {e}");
                continue;
            }
        };
        match td::parse_td(&text) {
            Ok(thing) => devices.push(to_device(url, thing)),
            Err(e) => warn!("{url}: not a valid Thing Description: {e:?}"),
        }
    }
    devices
}

/// Properties become environment variables in the pod that uses the device.
fn to_device(url: &str, thing: td::Thing) -> Device {
    // Placeholder: Asya decides in milestone 3 what identifies a Thing with no id.
    let id = thing.id.unwrap_or_else(|| url.to_string());
    Device {
        properties: HashMap::from([
            ("WOT_TD_URL".to_string(), url.to_string()),
            ("WOT_THING_ID".to_string(), id.clone()),
            ("WOT_TITLE".to_string(), thing.title),
        ]),
        id,
        mounts: Vec::new(),
        device_specs: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_settings_and_uses_default_interval() {
        let d: WotDiscoveryDetails =
            deserialize_discovery_details("things: [\"http://pump/.well-known/wot\"]").unwrap();
        assert_eq!(d.things, ["http://pump/.well-known/wot"]);
        assert_eq!(d.poll_interval_seconds, 10);
    }

    #[test]
    fn a_misspelled_setting_is_an_error() {
        let d = deserialize_discovery_details::<WotDiscoveryDetails>("things: []\npollSeconds: 5");
        assert!(d.is_err());
    }

    // Placeholder behavior, see `to_device`. Change this test if Asya decides otherwise.
    #[test]
    fn a_thing_without_an_id_is_identified_by_its_url() {
        let thing = td::Thing {
            id: None,
            title: "Pump".to_string(),
        };
        let device = to_device("http://pump", thing);
        assert_eq!(device.id, "http://pump");
        assert_eq!(device.properties["WOT_TITLE"], "Pump");
    }
}
