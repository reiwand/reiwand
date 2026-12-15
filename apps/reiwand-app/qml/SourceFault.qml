import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Column {
    id: fault

    required property string name
    required property string error
    property bool open: false
    readonly property string details: error + "\n" + App.tr("More in the system log: %1", "journalctl --user -e")

    function copy() {
        board.text = details;
        board.selectAll();
        board.copy();
        board.deselect();
        applicationWindow().showPassiveNotification(App.tr("Details copied"), "short");
    }

    leftPadding: Look.rowSide
    rightPadding: Look.rowEnd
    spacing: Look.e2
    visible: error !== ""

    Text {
        width: fault.width - fault.leftPadding - fault.rightPadding
        text: fault.error !== "" ? Faults.source(fault.name, fault.error) : ""
        wrapMode: Text.WordWrap
        font.family: Look.textFont
        font.pixelSize: Look.tFoot
        color: Tone.of("amber", false, Look.mist)
    }

    Row {
        spacing: Look.buttonGap

        QQC2.Button {
            flat: true
            text: App.tr("Details")
            icon.name: fault.open ? "caret-down" : "caret-right"
            onClicked: fault.open = !fault.open
        }

        QQC2.Button {
            flat: true
            visible: fault.open
            text: App.tr("Copy details")
            icon.name: "copy"
            onClicked: fault.copy()
        }
    }

    Text {
        width: fault.width - fault.leftPadding - fault.rightPadding
        visible: fault.open
        text: fault.details
        wrapMode: Text.WrapAnywhere
        textFormat: Text.PlainText
        font.family: Look.fixedFont
        font.pixelSize: Look.tFoot
        color: Look.mist
    }

    TextEdit {
        id: board

        visible: false
    }
}
