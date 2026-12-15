import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Dialog {
    id: dialog

    required property var page
    required property string into
    property string file: ""
    property var info: null

    function pick(path) {
        file = path;
        info = JSON.parse(page.editor.rig("", JSON.stringify({
            "model_info": {
                "file": path
            }
        })) || "null");
    }

    function choose() {
        file = "";
        info = null;
        files.open();
    }

    function name() {
        return file.split("/").pop().replace(/\.glb$/i, "").toLowerCase().replace(/[^a-z0-9_]+/g, "_").replace(/^_+|_+$/g, "") || "model";
    }

    title: App.tr("3D model from a file")
    standardButtons: Kirigami.Dialog.Ok | Kirigami.Dialog.Cancel
    onOpened: {
        standardButton(Kirigami.Dialog.Ok).enabled = Qt.binding(() => dialog.file !== "" && !dialog.info?.error);
    }
    onAccepted: page.run("add_layer", {
            "kind": "model",
            "file": file,
            "name": name(),
            "into": into || undefined
        })

    ColumnLayout {
        QQC2.Button {
            icon.name: "document-open"
            text: dialog.file ? dialog.file.split("/").pop() : App.tr("Pick a binary glTF file")
            onClicked: files.open()
        }

        QQC2.Label {
            Layout.preferredWidth: Kirigami.Units.gridUnit * 22
            wrapMode: Text.Wrap
            visible: dialog.info?.error !== undefined
            color: Look.coral
            text: dialog.info?.error ?? ""
        }

        SceneModelInfo {
            Layout.preferredWidth: Kirigami.Units.gridUnit * 22
            info: dialog.info
        }

        QQC2.Label {
            Layout.preferredWidth: Kirigami.Units.gridUnit * 22
            wrapMode: Text.Wrap
            font.pixelSize: Look.tFoot
            text: App.tr("FBX and OBJ files open in Blender and leave it as binary glTF (.glb); the guide in the documentation tells how.")
        }
    }

    Chooser {
        id: files

        nameFilters: [App.tr("Binary glTF models") + " (*.glb)"]
        onAccepted: {
            dialog.pick(App.path(selectedFile));
            dialog.visible || dialog.open();
        }
    }
}
