use akri_discovery_utils::discovery::discovery_handler::{
    REGISTER_AGAIN_CHANNEL_CAPACITY, run_discovery_handler,
};
use akri_wot_discovery::{DISCOVERY_HANDLER_NAME, discovery_handler::WotDiscoveryHandler};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync + 'static>> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let (register_sender, register_receiver) =
        tokio::sync::mpsc::channel(REGISTER_AGAIN_CHANNEL_CAPACITY);
    // Shared: a Thing on the network can be reached from any node, unlike a USB device.
    let shared = true;
    let handler = run_discovery_handler(
        WotDiscoveryHandler::new(register_sender),
        register_receiver,
        DISCOVERY_HANDLER_NAME,
        shared,
    );
    // Without this, Kubernetes waits 30 s for the handler to stop and then kills it.
    let mut stop = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        result = handler => result,
        _ = stop.recv() => {
            log::info!("asked to stop");
            Ok(())
        }
    }
}
