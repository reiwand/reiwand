import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

SmallPanel {
    id: dialog

    required property var maps
    readonly property var missing: JSON.parse(maps.assets || "[]").filter(asset => !asset.installed && !asset.inpaint)

    title: App.tr("Download the depth model?")
    width: Look.smallPanel * 3 / 2
    quiet: App.tr("Cancel")
    primary: App.tr("Download")
    primaryIcon: "download"
    ready: dialog.maps.allowed && dialog.missing.length > 0
    onAccepted: dialog.maps.download()
    foot: [
        QQC2.Button {
            text: App.tr("Install from a file…")
            icon.name: "document-open"
            onClicked: files.open()
        }
    ]

    ColumnLayout {
        width: dialog.width - 2 * Look.e4

        QQC2.Label {
            Layout.fillWidth: true
            text: App.tr("Depth maps are estimated on this computer by a model that is not included. The picture never leaves it; these files are downloaded once, checked against their SHA-256 and kept in your data folder:")
            wrapMode: Text.Wrap
        }

        Repeater {
            model: dialog.missing

            delegate: QQC2.Label {
                required property var modelData

                Layout.fillWidth: true
                text: App.tr("%1: %2 from %3, license %4", modelData.title, modelData.size, modelData.hosts, modelData.license)
                wrapMode: Text.Wrap
            }
        }

        StatusLine {
            Layout.fillWidth: true
            visible: !dialog.maps.allowed
            tone: "amber"
            text: App.tr("Downloads are turned off")
            action: App.tr("Turn on")
            onActed: App.act("SetOption", ["models.allow_download", "true"])
        }
    }

    Chooser {
        id: files

        onAccepted: {
            dialog.maps.install(selectedFile.toString());
            dialog.close();
        }
    }
}
