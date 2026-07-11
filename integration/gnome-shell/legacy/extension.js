const {Gio, St} = imports.gi;
const Main = imports.ui.main;
const PanelMenu = imports.ui.panelMenu;

const APP_ID = 'io.github.macoscontrolcenter.PopOS';

class ControlCenterIndicator extends PanelMenu.Button {
    _init() {
        super._init(0.0, 'macOS Control Center for Pop!_OS', false);
        this.add_child(new St.Icon({
            icon_name: 'preferences-system-symbolic',
            style_class: 'system-status-icon',
        }));
        this.connect('button-press-event', () => {
            const appInfo = Gio.DesktopAppInfo.new(`${APP_ID}.desktop`);
            if (appInfo) {
                appInfo.launch([], null);
            } else {
                try {
                    Gio.Subprocess.new(['macos-control-center-popos'], Gio.SubprocessFlags.NONE);
                } catch (error) {
                    logError(error, 'Não foi possível abrir o Control Center');
                }
            }
            return St.EVENT_STOP;
        });
    }
}

class Extension {
    enable() {
        this._indicator = new ControlCenterIndicator();
        Main.panel.addToStatusArea('macos-control-center@manus', this._indicator, 1, 'right');
    }

    disable() {
        this._indicator?.destroy();
        this._indicator = null;
    }
}

function init() {
    return new Extension();
}
