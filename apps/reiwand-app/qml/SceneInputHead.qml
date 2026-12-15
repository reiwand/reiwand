import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

RowLayout {
    id: head

    required property var input
    property Component editor: null
    readonly property var field: input.field
    readonly property real indent: input.Layout.leftMargin

    Layout.fillWidth: true
    Layout.minimumHeight: Look.fieldHeight
    spacing: Look.desk ? Look.e1 : Look.e2

    QQC2.Label {
        id: name

        Layout.fillWidth: true
        Layout.maximumWidth: head.editor === null || !Look.desk ? Number.POSITIVE_INFINITY : DeskLook.label - head.indent
        Layout.minimumWidth: head.editor === null ? 0 : Math.min(implicitWidth, Math.max(Look.e7, Math.ceil(word.advanceWidth)))
        Layout.preferredWidth: head.editor === null ? -1 : Look.desk ? DeskLook.label - head.indent : Math.min(implicitWidth, Look.e8 * 2)
        text: head.field.title || SceneWords.label(head.field.key, head.field.pointer)
        color: !enabled ? Look.mistLow : head.editor === null ? Look.frost : Look.mist
        font.bold: head.field.widget === "group" || head.field.widget === "variant"
        wrapMode: Text.Wrap
        QQC2.ToolTip.text: head.field.help ?? ""
        QQC2.ToolTip.visible: hint.hovered && (head.field.help ?? "") !== ""

        HoverHandler {
            id: hint
        }

        TextMetrics {
            id: word

            font: name.font
            text: name.text.split(" ").reduce((widest, part) => part.length > widest.length ? part : widest, "")
        }
    }

    Loader {
        id: edit

        z: {
            for (let at = Window.activeFocusItem; at; at = at.parent)
                if (at === edit)
                    return 1;
            return 0;
        }
        Layout.fillWidth: true
        Layout.preferredWidth: 0
        Layout.minimumWidth: item?.Layout.minimumWidth ?? 0
        active: head.editor !== null
        visible: active
        sourceComponent: head.editor
    }

    QQC2.Label {
        visible: !!head.field.unit
        text: head.field.unit ?? ""
        color: Look.mist
    }

    SceneShapeThumb {
        readonly property var found: head.field.pointer.match(/\/layers\/\d+\/shape\/(\w+)$/)

        kind: found ? found[1] : ""
        value: head.field.value
        visible: found !== null
    }

    QQC2.ToolButton {
        visible: head.field.widget === "group" && !head.field.set
        icon.name: "list-add"
        text: App.tr("Add")
        onClicked: head.input.commit(head.field.sample)
    }

    QQC2.ToolButton {
        visible: head.field.set && !head.field.required && head.field.widget !== "computed"
        icon.name: "edit-reset"
        text: head.field.widget === "group" ? App.tr("Remove") : App.tr("Default")
        display: QQC2.AbstractButton.IconOnly
        QQC2.ToolTip.text: text
        QQC2.ToolTip.visible: hovered
        onClicked: head.input.page.run("remove", {
            "pointer": head.field.pointer
        })
    }

    SceneBind {
        visible: head.field.bindable
        page: head.input.page
        field: head.field
    }
}
