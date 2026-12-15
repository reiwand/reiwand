import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import QtCore as Core
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

ColumnLayout {
    id: address

    property string text: ""
    property string key: ""
    property bool copied: false
    readonly property alias field: field
    readonly property string rest: text.indexOf("?") >= 0 ? text.slice(text.indexOf("?")) : ""
    readonly property string shown: web.text.trim() !== "" && rest !== "" ? web.text.trim().replace(/\/+$/, "") + rest : text
    readonly property Core.Settings kept: Core.Settings {
        property string webs: "{}"

        location: Core.StandardPaths.writableLocation(Core.StandardPaths.ConfigLocation) + "/reiwand/window.conf"
        category: "repositories"
    }

    function copy() {
        field.selectAll();
        field.copy();
        field.deselect();
        copied = true;
    }

    function keep() {
        if (key === "")
            return;
        const webs = JSON.parse(kept.webs || "{}");
        webs[key] = web.text.trim();
        kept.webs = JSON.stringify(webs);
    }

    visible: text !== ""
    spacing: Kirigami.Units.smallSpacing
    onTextChanged: copied = false
    onKeyChanged: web.text = JSON.parse(kept.webs || "{}")[key] ?? ""

    QQC2.Label {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: App.tr("Address to add this repository. Give it to whoever installs from it.")
    }

    QQC2.TextField {
        id: web

        Layout.fillWidth: true
        placeholderText: App.tr("Web address where it is published")
        Accessible.name: App.tr("Web address where it is published")
        onTextEdited: {
            address.copied = false;
            address.keep();
        }
    }

    RowLayout {
        Layout.fillWidth: true

        QQC2.TextField {
            id: field

            Layout.fillWidth: true
            readOnly: true
            text: address.shown
            Accessible.name: App.tr("Repository address")
        }

        QQC2.Button {
            icon.name: "edit-copy"
            text: address.copied ? App.tr("Copied") : App.tr("Copy the address")
            onClicked: address.copy()
        }
    }
}
