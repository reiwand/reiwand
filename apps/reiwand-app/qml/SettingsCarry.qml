import QtQuick
import io.github.reiwand.app

FocusScope {
    id: part

    required property var page
    property var exporter: null
    property var importer: null

    function exporting() {
        exporter = exporter ?? Qt.createComponent("CarryExport.qml").createObject(applicationWindow());
        exporter.opener = send;
        exporter.offer();
    }

    function importing() {
        importer = importer ?? Qt.createComponent("CarryImport.qml").createObject(applicationWindow());
        importer.opener = take;
        importer.begin();
    }

    implicitHeight: rows.height

    ListRows {
        id: rows

        ListRow {
            id: send

            text: App.tr("Export my configuration…")
            note: App.tr("One file to take your repositories, lists and favorites to another computer")
            kind: "page"
            onOpened: part.exporting()
        }

        ListRow {
            id: take

            text: App.tr("Import a configuration…")
            note: App.tr("Adds what the file brings; nothing you have is replaced")
            kind: "page"
            onOpened: part.importing()
        }
    }
}
