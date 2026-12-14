import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: kin

    required property var host
    readonly property var pkg: host.pkg
    readonly property var base: host.details.base ?? null
    readonly property var variants: host.details.variants ?? []
    readonly property string repo: host.details.installed?.repo_id ?? ""
    readonly property int count: variants.length + (pkg?.base ? 1 : 0)

    spacing: Look.e2

    ListRow {
        id: presets

        Layout.fillWidth: true
        kind: "expand"
        off: kin.count === 0
        text: App.tr("Presets installed as wallpapers")
        value: kin.count === 0 ? App.tr("None") : String(kin.count)
        note: off ? App.tr("No wallpaper in your library is a preset of this one") : App.tr("Wallpapers that start from this one with other settings")
    }

    ListRow {
        Layout.fillWidth: true
        visible: presets.open && !!kin.pkg?.base
        kind: "text"
        text: kin.base ? App.tr("Preset of %1", kin.base.name) : App.tr("Preset of %1, which is not installed", kin.pkg?.base ?? "")
        words: kin.base ? [
            {
                "text": App.tr("Show")
            }
        ] : [
            {
                "text": App.tr("Install it"),
                "icon": "download"
            }
        ]
        off: !kin.base && (kin.repo === "" || App.cut)
        onWorded: {
            if (kin.base)
                kin.host.show(kin.base.uid);
            else
                App.act("Install", [kin.repo + "/" + kin.pkg.id + "@" + kin.pkg.version, false, false], "Repos1");
        }
    }

    Repeater {
        model: presets.open ? kin.variants : []

        delegate: ListRow {
            required property var modelData

            Layout.fillWidth: true
            kind: "text"
            text: modelData.name
            words: [
                {
                    "text": App.tr("Apply")
                }
            ]
            onWorded: kin.host.apply(modelData.uid)
        }
    }
}
