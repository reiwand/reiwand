import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Item {
    id: search

    required property var bar
    required property var panel
    readonly property alias find: find
    readonly property alias filters: filters

    signal sent

    implicitWidth: find.implicitWidth
    implicitHeight: find.implicitHeight

    SearchBox {
        id: find

        anchors.fill: parent
        placeholder: search.bar.worded && search.bar.word > 0 ? App.tr("Search in %1", search.bar.names[search.bar.word]) : App.trc("action", "Search")
        onTextChanged: wait.restart()
        onAccepted: {
            wait.stop();
            search.sent();
        }
    }

    Timer {
        id: wait

        interval: 250
        onTriggered: search.sent()
    }

    Row {
        parent: find.ends
        anchors.verticalCenter: parent.verticalCenter
        spacing: Look.e2

        PiecesKey {
            id: findKey

            visible: find.text === "" && !find.activeFocus
            anchors.verticalCenter: parent.verticalCenter
            text: App.trc("key", "Ctrl F")
        }

        QQC2.ToolButton {
            id: filters

            anchors.verticalCenter: parent.verticalCenter
            height: find.endButton
            width: display === QQC2.AbstractButton.IconOnly ? height : implicitWidth
            focusPolicy: Qt.TabFocus
            icon.name: "funnel"
            text: search.bar.model.terms.length > 0 ? App.tr("Filters · %1", search.bar.model.terms.length) : App.tr("Filters")
            display: search.bar.model.terms.length > 0 ? QQC2.AbstractButton.TextBesideIcon : QQC2.AbstractButton.IconOnly
            checked: search.panel.opened
            onClicked: search.panel.opened ? search.panel.close() : search.panel.open()
            QQC2.ToolTip.text: text
            QQC2.ToolTip.visible: hovered
        }
    }
}
