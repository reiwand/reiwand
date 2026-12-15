import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: condition

    required property var host
    readonly property var value: host.field.value
    readonly property string shown: typeof value === "string" ? value : value && Object.keys(value).length ? JSON.stringify(value) : ""
    readonly property string own: host.field.pointer.split("/")[3] ?? ""
    readonly property var others: {
        host.page.view;
        const all = JSON.parse(host.page.editor.value("/manifest/properties") || "{}") ?? {};
        return Object.keys(all).filter(id => id !== own);
    }
    readonly property var signs: ["==", "!=", "<", ">"]
    readonly property alias written: written
    readonly property alias which: which
    readonly property alias sign: sign
    readonly property alias wanted: wanted
    property string problem: ""

    function literal(text) {
        const plain = text.trim();
        const quote = String.fromCharCode(39);
        return /^-?\d+(\.\d+)?$/.test(plain) || plain === "true" || plain === "false" ? plain : quote + plain.split(quote).join("") + quote;
    }

    function joined() {
        const part = others[which.currentIndex] + " " + signs[sign.currentIndex] + " " + literal(wanted.text);
        return shown === "" ? part : shown + " && " + part;
    }

    function save(text) {
        problem = host.page.editor.condition(host.field.pointer, text);
        if (text === shown || problem !== "")
            return;
        host.page.run("condition", {
            "id": own,
            "enabled": host.field.key === "enabled_if",
            "text": text
        });
    }

    QQC2.TextField {
        id: written

        Layout.fillWidth: true
        text: condition.shown
        placeholderText: App.tr("Always")
        Accessible.name: App.tr("Condition")
        onTextEdited: condition.problem = condition.host.page.editor.condition(condition.host.field.pointer, text)
        onEditingFinished: condition.save(text)
    }

    RowLayout {
        Layout.fillWidth: true
        visible: condition.others.length > 0

        QQC2.ComboBox {
            id: which

            Layout.fillWidth: true
            model: condition.others
            Accessible.name: App.tr("Property")
        }

        QQC2.ComboBox {
            id: sign

            Layout.fillWidth: true
            model: [App.tr("is"), App.tr("is not"), App.tr("is less than"), App.tr("is more than")]
            Accessible.name: App.tr("Comparison")
        }
    }

    RowLayout {
        Layout.fillWidth: true
        visible: condition.others.length > 0

        QQC2.TextField {
            id: wanted

            Layout.fillWidth: true
            placeholderText: App.tr("Value")
            Accessible.name: placeholderText
        }

        QQC2.Button {
            icon.name: "list-add"
            text: condition.shown === "" ? App.tr("Set") : App.tr("And also")
            enabled: wanted.text.trim() !== ""
            onClicked: {
                condition.save(condition.joined());
                if (condition.problem === "")
                    wanted.clear();
            }
        }
    }

    QQC2.Label {
        Layout.fillWidth: true
        visible: condition.problem !== ""
        text: condition.problem
        color: Look.coral
        wrapMode: Text.Wrap
    }
}
