import Gio from 'gi://Gio';
import St from 'gi://St';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const APP_ID = 'io.github.macoscontrolcenter.PopOS';

class ControlCenterIndicator extends PanelMenu.Button {
    constructor() {
        super(0.0, 'macOS Control Center for Pop!_OS', false);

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
                    Gio.Subprocess.new(
                        ['macos-control-center-popos'],
                        Gio.SubprocessFlags.NONE,
                    );
                } catch (error) {
                    console.error(`Não foi possível abrir o Control Center: ${error}`);
                }
            }
            return St.EVENT_STOP;
        });
    }
}

export default class MacOSControlCenterExtension extends Extension {
    enable() {
        this._indicator = new ControlCenterIndicator();
        Main.panel.addToStatusArea(this.uuid, this._indicator, 1, 'right');
    }

    disable() {
        this._indicator?.destroy();
        this._indicator = null;
    }
}
