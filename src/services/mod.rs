pub mod audio;
pub mod autostart;
pub mod battery;
pub mod bluetooth;
pub mod brightness;
pub mod command;
pub mod desktop;
pub mod media;
pub mod night_light;
pub mod power;
pub mod wifi;

#[derive(Debug, Clone)]
pub struct SystemState {
    pub autostart_enabled: bool,
    pub wifi: wifi::WifiState,
    pub bluetooth: bluetooth::BluetoothState,
    pub audio: audio::AudioState,
    pub brightness: brightness::BrightnessState,
    pub night_light: night_light::NightLightState,
    pub battery: battery::BatteryState,
    pub media: media::MediaState,
    pub system: desktop::SystemInfo,
}

impl SystemState {
    pub fn collect() -> Self {
        Self {
            autostart_enabled: autostart::is_enabled(),
            wifi: wifi::state(),
            bluetooth: bluetooth::state(),
            audio: audio::state(),
            brightness: brightness::state(),
            night_light: night_light::state(),
            battery: battery::state(),
            media: media::state(),
            system: desktop::system_info(),
        }
    }
}
