use crate::services::{self, power::PowerAction, SystemState};
use adw::prelude::*;
use gtk::{gdk, glib, Align, Orientation};

type SliderAction = (&'static str, Box<dyn Fn() + 'static>);

pub fn build_ui(app: &adw::Application) {
    load_css();
    let state = SystemState::collect();

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Control Center")
        .default_width(540)
        .default_height(760)
        .resizable(true)
        .build();
    window.add_css_class("control-center-window");

    let toolbar = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_title(false);
    toolbar.add_top_bar(&header);

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    let root = gtk::Box::new(Orientation::Vertical, 14);
    root.add_css_class("control-center");
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(10);
    root.set_margin_end(10);
    scrolled.set_child(Some(&root));
    toolbar.set_content(Some(&scrolled));
    window.set_content(Some(&toolbar));

    root.append(&hero(&state));
    root.append(&quick_controls(&state));
    root.append(&section_label("Áudio e tela"));
    root.append(&slider_controls(&state));
    root.append(&section_label("Reprodução"));
    root.append(&media_card(&state));
    root.append(&section_label("Sistema"));
    root.append(&system_card(&state));
    root.append(&power_actions());

    window.present();
}

fn load_css() {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(include_str!("../assets/style.css"));
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
}

fn hero(state: &SystemState) -> gtk::Widget {
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    row.add_css_class("hero");

    let text = gtk::Box::new(Orientation::Vertical, 2);
    text.set_hexpand(true);
    let title = gtk::Label::new(Some("Control Center"));
    title.add_css_class("hero-title");
    title.set_halign(Align::Start);
    let subtitle = gtk::Label::new(Some(&format!(
        "{} · {}",
        state.system.desktop.label(),
        state.system.os
    )));
    subtitle.add_css_class("hero-subtitle");
    subtitle.set_halign(Align::Start);
    subtitle.set_ellipsize(gtk::pango::EllipsizeMode::End);
    text.append(&title);
    text.append(&subtitle);

    let battery_text = if state.battery.available {
        format!("{}% · {}", state.battery.percent, state.battery.status)
    } else {
        "Desktop".to_string()
    };
    let battery = gtk::Label::new(Some(&battery_text));
    battery.add_css_class("battery-pill");
    battery.set_valign(Align::Center);

    row.append(&text);
    row.append(&battery);
    row.upcast()
}

fn quick_controls(state: &SystemState) -> gtk::Widget {
    let grid = gtk::Grid::builder()
        .column_spacing(12)
        .row_spacing(12)
        .column_homogeneous(true)
        .build();

    let wifi = toggle_card(
        "Wi-Fi",
        &state.wifi.network,
        "network-wireless-symbolic",
        state.wifi.enabled,
        state.wifi.available,
        Box::new(|enabled| log_error("Wi-Fi", services::wifi::set_enabled(enabled))),
        Some(Box::new(|| {
            log_error("Redes", services::wifi::open_networks());
        })),
    );

    let bluetooth_subtitle = if state.bluetooth.connected_devices.is_empty() {
        if state.bluetooth.enabled {
            "Ligado"
        } else {
            "Desligado"
        }
        .to_string()
    } else {
        state.bluetooth.connected_devices.join(", ")
    };
    let bluetooth = toggle_card(
        "Bluetooth",
        &bluetooth_subtitle,
        "bluetooth-symbolic",
        state.bluetooth.enabled,
        state.bluetooth.available,
        Box::new(|enabled| {
            log_error("Bluetooth", services::bluetooth::set_enabled(enabled));
        }),
        Some(Box::new(|| {
            log_error("Bluetooth", services::bluetooth::open_settings());
        })),
    );

    let night_light = toggle_card(
        "Modo noturno",
        if state.night_light.enabled {
            "Ativo"
        } else {
            "Inativo"
        },
        "night-light-symbolic",
        state.night_light.enabled,
        state.night_light.available,
        Box::new(|enabled| {
            log_error("Modo noturno", services::night_light::set_enabled(enabled));
        }),
        None,
    );

    let settings = action_card(
        "Configurações",
        state.system.desktop.label(),
        "preferences-system-symbolic",
        || log_error("Configurações", services::desktop::open_settings()),
    );

    grid.attach(&wifi, 0, 0, 1, 1);
    grid.attach(&bluetooth, 1, 0, 1, 1);
    grid.attach(&night_light, 0, 1, 1, 1);
    grid.attach(&settings, 1, 1, 1, 1);
    grid.upcast()
}

fn toggle_card(
    title: &str,
    subtitle: &str,
    icon_name: &str,
    active: bool,
    available: bool,
    on_toggle: Box<dyn Fn(bool) + 'static>,
    on_details: Option<Box<dyn Fn() + 'static>>,
) -> gtk::Widget {
    let card = gtk::Box::new(Orientation::Vertical, 10);
    card.add_css_class("control-card");
    card.set_hexpand(true);

    let top = gtk::Box::new(Orientation::Horizontal, 10);
    let icon = gtk::Image::from_icon_name(icon_name);
    icon.set_pixel_size(22);
    icon.add_css_class("card-icon");
    let toggle = gtk::Switch::builder()
        .active(active)
        .sensitive(available)
        .valign(Align::Center)
        .build();
    toggle.connect_active_notify(move |switch| on_toggle(switch.is_active()));
    top.append(&icon);
    top.append(&gtk::Box::new(Orientation::Horizontal, 0));
    top.last_child().expect("spacer").set_hexpand(true);
    top.append(&toggle);

    let title_label = gtk::Label::new(Some(title));
    title_label.add_css_class("card-title");
    title_label.set_halign(Align::Start);
    let subtitle_label = gtk::Label::new(Some(subtitle));
    subtitle_label.add_css_class("card-subtitle");
    subtitle_label.set_halign(Align::Start);
    subtitle_label.set_ellipsize(gtk::pango::EllipsizeMode::End);

    card.append(&top);
    card.append(&title_label);
    card.append(&subtitle_label);

    if !available {
        let badge = gtk::Label::new(Some("Dependência ausente"));
        badge.add_css_class("na-pill");
        badge.set_halign(Align::Start);
        card.append(&badge);
    }

    if let Some(callback) = on_details {
        let button = gtk::Button::builder()
            .label("Abrir")
            .halign(Align::Start)
            .css_classes(["flat"])
            .build();
        button.connect_clicked(move |_| callback());
        card.append(&button);
    }

    card.upcast()
}

fn action_card(
    title: &str,
    subtitle: &str,
    icon_name: &str,
    callback: impl Fn() + 'static,
) -> gtk::Widget {
    let button = gtk::Button::new();
    button.add_css_class("control-card");
    button.connect_clicked(move |_| callback());

    let content = gtk::Box::new(Orientation::Vertical, 8);
    let icon = gtk::Image::from_icon_name(icon_name);
    icon.set_pixel_size(22);
    icon.add_css_class("card-icon");
    icon.set_halign(Align::Start);
    let title_label = gtk::Label::new(Some(title));
    title_label.add_css_class("card-title");
    title_label.set_halign(Align::Start);
    let subtitle_label = gtk::Label::new(Some(subtitle));
    subtitle_label.add_css_class("card-subtitle");
    subtitle_label.set_halign(Align::Start);
    content.append(&icon);
    content.append(&title_label);
    content.append(&subtitle_label);
    button.set_child(Some(&content));
    button.upcast()
}

fn slider_controls(state: &SystemState) -> gtk::Widget {
    let container = gtk::Box::new(Orientation::Vertical, 12);

    let audio = slider_card(
        "Volume",
        "audio-volume-high-symbolic",
        state.audio.volume.min(100),
        state.audio.available,
        |value| log_error("Volume", services::audio::set_volume(value)),
        Some((
            if state.audio.muted {
                "Ativar som"
            } else {
                "Silenciar"
            },
            Box::new(|| log_error("Mudo", services::audio::toggle_mute())),
        )),
    );
    let brightness = slider_card(
        "Brilho",
        "display-brightness-symbolic",
        state.brightness.percent,
        state.brightness.available,
        |value| log_error("Brilho", services::brightness::set_percent(value)),
        None,
    );
    container.append(&audio);
    container.append(&brightness);
    container.upcast()
}

fn slider_card(
    title: &str,
    icon_name: &str,
    value: u32,
    available: bool,
    on_change: impl Fn(u32) + 'static,
    action: Option<SliderAction>,
) -> gtk::Widget {
    let card = gtk::Box::new(Orientation::Vertical, 10);
    card.add_css_class("control-card");
    let row = gtk::Box::new(Orientation::Horizontal, 10);
    let icon = gtk::Image::from_icon_name(icon_name);
    icon.set_pixel_size(20);
    icon.add_css_class("card-icon");
    let label = gtk::Label::new(Some(title));
    label.add_css_class("card-title");
    label.set_hexpand(true);
    label.set_halign(Align::Start);
    row.append(&icon);
    row.append(&label);

    if let Some((button_label, callback)) = action {
        let button = gtk::Button::with_label(button_label);
        button.add_css_class("flat");
        button.connect_clicked(move |_| callback());
        row.append(&button);
    }

    let scale = gtk::Scale::with_range(Orientation::Horizontal, 0.0, 100.0, 1.0);
    scale.set_value(f64::from(value));
    scale.set_draw_value(false);
    scale.set_sensitive(available);
    scale.connect_value_changed(move |scale| on_change(slider_value(scale.value())));
    card.append(&row);
    card.append(&scale);
    card.upcast()
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn slider_value(value: f64) -> u32 {
    value.round().clamp(0.0, 100.0) as u32
}

fn media_card(state: &SystemState) -> gtk::Widget {
    let card = gtk::Box::new(Orientation::Vertical, 10);
    card.add_css_class("media-card");
    let title = gtk::Label::new(Some(if state.media.title.is_empty() {
        "Nada tocando"
    } else {
        &state.media.title
    }));
    title.add_css_class("media-title");
    title.set_halign(Align::Start);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    let artist = gtk::Label::new(Some(if state.media.artist.is_empty() {
        "Player MPRIS não detectado"
    } else {
        &state.media.artist
    }));
    artist.add_css_class("card-subtitle");
    artist.set_halign(Align::Start);

    let controls = gtk::Box::new(Orientation::Horizontal, 8);
    controls.set_halign(Align::Center);
    let previous = icon_button("media-skip-backward-symbolic", "Anterior");
    previous.connect_clicked(|_| log_error("Mídia", services::media::previous()));
    let play = icon_button(
        if state.media.playing {
            "media-playback-pause-symbolic"
        } else {
            "media-playback-start-symbolic"
        },
        "Reproduzir ou pausar",
    );
    play.connect_clicked(|_| log_error("Mídia", services::media::play_pause()));
    let next = icon_button("media-skip-forward-symbolic", "Próxima");
    next.connect_clicked(|_| log_error("Mídia", services::media::next()));
    controls.append(&previous);
    controls.append(&play);
    controls.append(&next);

    card.append(&title);
    card.append(&artist);
    card.append(&controls);
    card.set_sensitive(state.media.available);
    card.upcast()
}

fn system_card(state: &SystemState) -> gtk::Widget {
    let card = gtk::Box::new(Orientation::Vertical, 8);
    card.add_css_class("system-card");
    card.append(&info_row("Sistema", &state.system.os));
    card.append(&info_row("Kernel", &state.system.kernel));
    card.append(&info_row("Desktop", state.system.desktop.label()));
    card.append(&autostart_row(state.autostart_enabled));
    if state.battery.available {
        card.append(&info_row(
            "Bateria",
            &format!("{}% · {}", state.battery.percent, state.battery.status),
        ));
    }
    card.upcast()
}

fn autostart_row(enabled: bool) -> gtk::Widget {
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    let text = gtk::Box::new(Orientation::Vertical, 2);
    text.set_hexpand(true);
    let title = gtk::Label::new(Some("Abrir ao iniciar a sessão"));
    title.add_css_class("card-title");
    title.set_halign(Align::Start);
    let subtitle = gtk::Label::new(Some("Cria uma entrada XDG de inicialização automática"));
    subtitle.add_css_class("muted-label");
    subtitle.set_halign(Align::Start);
    text.append(&title);
    text.append(&subtitle);

    let toggle = gtk::Switch::builder()
        .active(enabled)
        .valign(Align::Center)
        .build();
    toggle.connect_active_notify(|switch| {
        log_error(
            "Inicialização automática",
            services::autostart::set_enabled(switch.is_active()),
        );
    });
    row.append(&text);
    row.append(&toggle);
    row.upcast()
}

fn info_row(label: &str, value: &str) -> gtk::Widget {
    let row = gtk::Box::new(Orientation::Horizontal, 12);
    let left = gtk::Label::new(Some(label));
    left.add_css_class("card-title");
    left.set_halign(Align::Start);
    left.set_hexpand(true);
    let right = gtk::Label::new(Some(value));
    right.add_css_class("muted-label");
    right.set_halign(Align::End);
    right.set_ellipsize(gtk::pango::EllipsizeMode::End);
    row.append(&left);
    row.append(&right);
    row.upcast()
}

fn power_actions() -> gtk::Widget {
    let row = gtk::Box::new(Orientation::Horizontal, 8);
    row.set_homogeneous(true);
    for (label, icon, action, destructive) in [
        (
            "Bloquear",
            "system-lock-screen-symbolic",
            PowerAction::Lock,
            false,
        ),
        (
            "Suspender",
            "media-playback-pause-symbolic",
            PowerAction::Suspend,
            false,
        ),
        (
            "Reiniciar",
            "system-reboot-symbolic",
            PowerAction::Reboot,
            false,
        ),
        (
            "Desligar",
            "system-shutdown-symbolic",
            PowerAction::PowerOff,
            true,
        ),
    ] {
        let button = gtk::Button::builder()
            .label(label)
            .tooltip_text(label)
            .build();
        button.set_icon_name(icon);
        button.add_css_class("action-button");
        if destructive {
            button.add_css_class("power-off");
        }
        button.connect_clicked(move |_| log_error(label, services::power::execute(action)));
        row.append(&button);
    }
    row.upcast()
}

fn section_label(text: &str) -> gtk::Widget {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("section-title");
    label.set_halign(Align::Start);
    label.upcast()
}

fn icon_button(icon: &str, tooltip: &str) -> gtk::Button {
    gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .css_classes(["circular"])
        .build()
}

fn log_error(context: &str, result: anyhow::Result<()>) {
    if let Err(error) = result {
        glib::g_warning!("macos-control-center-popos", "{context}: {error}");
    }
}
