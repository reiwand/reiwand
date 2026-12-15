import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

SmallPanel {
    id: dialog

    required property var editor
    readonly property var formats: [{
            "name": "PNG",
            "suffix": "png",
            "filter": App.tr("PNG pictures") + " (*.png)",
            "lossy": false
        }, {
            "name": "JPEG",
            "suffix": "jpg",
            "filter": App.tr("JPEG pictures") + " (*.jpg *.jpeg)",
            "lossy": true
        }, {
            "name": App.tr("Lossless WebP"),
            "suffix": "webp",
            "filter": App.tr("Lossless WebP pictures") + " (*.webp)",
            "lossy": false
        }, {
            "name": "AVIF",
            "suffix": "avif",
            "filter": App.tr("AVIF pictures") + " (*.avif)",
            "lossy": true
        }]
    readonly property var format: formats[kind.currentIndex] ?? formats[0]
    readonly property int quality: Math.round(level.value)
    readonly property int sideAcross: resize.checked ? across.value : 0
    readonly property int sideDown: resize.checked ? down.value : 0
    readonly property bool original: plain.checked

    function exercise() {
        if (quality !== 90 || sideAcross !== 0 || sideDown !== 0 || original)
            throw new Error("export: the dialog did not start with every value filled in");
        resize.checked = true;
        if (sideAcross !== 1920 || sideDown !== 1080)
            throw new Error("export: the size did not follow the resize box");
        resize.checked = false;
    }

    width: Look.smallPanel * 3 / 2
    title: App.tr("Export the picture")
    quiet: App.tr("Cancel")
    primary: App.tr("Choose the file…")
    primaryIcon: "document-export"
    onAccepted: files.open()

    ColumnLayout {
        width: dialog.width - 2 * Look.e4

        RowLayout {
            Layout.fillWidth: true

            QQC2.Label {
                text: App.tr("Format")
            }

            QQC2.ComboBox {
                id: kind

                Layout.fillWidth: true
                model: dialog.formats.map(format => format.name)
                Accessible.name: App.tr("Format")
            }
        }

        EditSlider {
            id: level

            visible: dialog.format.lossy
            text: App.tr("Quality")
            from: 1
            to: 100
            stepSize: 1
            value: 90
            onMoved: value => level.value = value
        }

        QQC2.CheckBox {
            id: resize

            text: App.tr("Resize to a size")
        }

        RowLayout {
            enabled: resize.checked

            QQC2.SpinBox {
                id: across

                from: 16
                to: 16384
                value: 1920
                editable: true
                Accessible.name: App.tr("Width")
            }

            QQC2.Label {
                text: "×"
            }

            QQC2.SpinBox {
                id: down

                from: 16
                to: 16384
                value: 1080
                editable: true
                Accessible.name: App.tr("Height")
            }

            QQC2.Label {
                text: App.tr("px")
            }
        }

        QQC2.Label {
            enabled: resize.checked
            text: App.tr("The picture is cropped to this shape.")
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }

        QQC2.CheckBox {
            id: plain

            text: App.tr("Without my edits, the original with its geometry")
        }
    }

    Chooser {
        id: files

        mode: Chooser.Save
        defaultSuffix: dialog.format.suffix
        nameFilters: [dialog.format.filter]
        onAccepted: dialog.editor.saveAs(selectedFile.toString(), dialog.quality, dialog.sideAcross, dialog.sideDown, dialog.original)
    }
}
