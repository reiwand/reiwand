import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

RowLayout {
    id: amountBox

    required property Item row
    required property bool lit
    readonly property alias field: number

    function begin() {
        number.forceActiveFocus(Qt.TabFocusReason);
        number.selectAll();
    }

    function shift(by) {
        const next = Math.max(0, Math.min(row.units.length - 1, row.unit + by));
        if (next !== row.unit) {
            row.unit = next;
            row.amounted(row.amount, row.unit);
        }
    }

    function typed(event) {
        if (event.text.length !== 1 || event.text < "0" || event.text > "9")
            return;
        begin();
        number.text = event.text;
        event.accepted = true;
    }

    function done() {
        number.focus = false;
        row.forceActiveFocus(Qt.TabFocusReason);
    }

    function send() {
        const value = parseInt(number.text, 10);
        if (value > 0 && value !== row.amount) {
            row.amount = value;
            row.amounted(row.amount, row.unit);
        } else {
            number.text = String(row.amount);
        }
    }

    visible: row.kind === "amount"
    spacing: Look.e3

    QQC2.TextField {
        id: number

        implicitWidth: 4 * Look.tBody
        implicitHeight: Look.controlHeight
        activeFocusOnTab: false
        enabled: !amountBox.row.off
        text: String(amountBox.row.amount)
        horizontalAlignment: Text.AlignRight
        inputMethodHints: Qt.ImhDigitsOnly
        validator: IntValidator {
            bottom: 1
            top: 9999
        }
        font.family: Look.textFont
        font.pixelSize: Look.tBody
        color: amountBox.lit ? Look.night : Look.frost
        palette.highlight: amountBox.lit ? Look.night : Look.moon
        selectedTextColor: amountBox.lit ? Look.frost : Look.night
        Accessible.name: amountBox.row.text

        background: Rectangle {
            radius: Look.radiusSmall
            color: amountBox.lit ? "transparent" : Look.nightHigh
            border.width: 1
            border.color: amountBox.lit ? Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0.35) : Look.nightLine
        }
        Keys.onEscapePressed: {
            text = String(amountBox.row.amount);
            amountBox.done();
        }
        Keys.onReturnPressed: amountBox.done()
        Keys.onEnterPressed: amountBox.done()
        Keys.onUpPressed: Keyboard.arrow(amountBox.row, false)
        Keys.onDownPressed: Keyboard.arrow(amountBox.row, true)
        onEditingFinished: amountBox.send()
    }

    Row {
        spacing: Look.e1

        Repeater {
            model: amountBox.row.units

            delegate: Rectangle {
                id: unit

                required property string modelData
                required property int index
                readonly property bool on: index === amountBox.row.unit

                implicitWidth: label.implicitWidth + 2 * Look.e2
                implicitHeight: Look.controlHeight
                radius: Look.radiusSmall
                color: on ? (amountBox.lit ? Look.night : Look.frost) : hover.hovered ? (amountBox.lit ? Qt.rgba(Look.night.r, Look.night.g, Look.night.b, 0.12) : Look.nightLine) : "transparent"
                Accessible.role: Accessible.RadioButton
                Accessible.name: modelData
                Accessible.checked: on

                Text {
                    id: label

                    anchors.centerIn: parent
                    text: unit.modelData
                    font.family: Look.textFont
                    font.pixelSize: Look.tValue
                    font.weight: unit.on ? Font.Bold : Font.Medium
                    color: unit.on ? (amountBox.lit ? Look.frost : Look.night) : amountBox.lit ? Look.night : Look.mist
                }

                HoverHandler {
                    id: hover
                }

                TapHandler {
                    enabled: !amountBox.row.off
                    onTapped: {
                        amountBox.row.forceActiveFocus(Qt.MouseFocusReason);
                        amountBox.row.step(unit.index - amountBox.row.unit);
                    }
                }
            }
        }
    }
}
