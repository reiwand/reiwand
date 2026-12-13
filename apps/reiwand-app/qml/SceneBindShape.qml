import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.Dialog {
    id: dialog

    required property var page
    required property var field
    readonly property var source: field.value ?? ({})
    readonly property bool yesNo: field.widget === "bool"
    readonly property var clamp: source.clamp ?? null

    function put(key, value) {
        page.run("set", {
                "pointer": field.pointer + "/" + key,
                "value": value
            });
    }

    function number(text) {
        const n = parseFloat(String(text).trim().replace(",", "."));
        return isFinite(n) ? n : null;
    }

    function shown(value) {
        return value === undefined || value === null ? "" : String(value);
    }

    function kept(low, high) {
        const a = number(low) ?? 0;
        const b = number(high) ?? 1;
        put("clamp", [Math.min(a, b), Math.max(a, b)]);
    }

    title: App.tr("Shape the value")
    standardButtons: Kirigami.Dialog.Close
    padding: Kirigami.Units.largeSpacing

    ColumnLayout {
        QQC2.CheckBox {
            objectName: "shapeInvert"
            text: dialog.yesNo ? App.tr("Turn yes into no and no into yes") : App.tr("Turn it around: 0 becomes 1 and 1 becomes 0")
            checked: dialog.source.invert === true
            onToggled: dialog.put("invert", checked)
        }

        QQC2.Label {
            visible: !dialog.yesNo
            text: App.tr("Then, in this order:")
        }

        GridLayout {
            visible: !dialog.yesNo
            columns: 2

            QQC2.Label {
                text: App.tr("Multiply by")
            }

            QQC2.TextField {
                objectName: "shapeScale"
                text: dialog.shown(dialog.source.scale)
                placeholderText: "1"
                Accessible.name: App.tr("Multiply by")
                onEditingFinished: dialog.put("scale", dialog.number(text))
            }

            QQC2.Label {
                text: App.tr("Then add")
            }

            QQC2.TextField {
                objectName: "shapeOffset"
                text: dialog.shown(dialog.source.offset)
                placeholderText: "0"
                Accessible.name: App.tr("Then add")
                onEditingFinished: dialog.put("offset", dialog.number(text))
            }

            QQC2.CheckBox {
                objectName: "shapeClamp"
                text: App.tr("Keep between")
                checked: dialog.clamp !== null
                onToggled: dialog.put("clamp", checked ? [0, 1] : null)
            }

            RowLayout {
                enabled: dialog.clamp !== null

                QQC2.TextField {
                    id: low

                    objectName: "shapeLow"
                    text: dialog.shown(dialog.clamp ? dialog.clamp[0] : null)
                    Accessible.name: App.tr("Lowest")
                    onEditingFinished: dialog.kept(low.text, high.text)
                }

                QQC2.Label {
                    text: App.tr("up to")
                }

                QQC2.TextField {
                    id: high

                    objectName: "shapeHigh"
                    text: dialog.shown(dialog.clamp ? dialog.clamp[1] : null)
                    Accessible.name: App.tr("Highest")
                    onEditingFinished: dialog.kept(low.text, high.text)
                }
            }
        }
    }
}
