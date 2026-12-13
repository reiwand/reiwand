import QtQuick
import QtQuick.Templates as T
import io.github.reiwand.app

T.Menu {
    id: control

    implicitWidth: Math.max(implicitBackgroundWidth + leftInset + rightInset, implicitContentWidth + leftPadding + rightPadding)
    implicitHeight: Math.max(implicitBackgroundHeight + topInset + bottomInset, implicitContentHeight + topPadding + bottomPadding)
    margins: 0
    overlap: 6
    padding: 6
    topPadding: 6 + callout.topBeak
    bottomPadding: 6 + callout.bottomBeak
    font.family: Look.textFont
    font.pixelSize: Look.tBody

    delegate: MenuItem {}

    contentItem: ListView {
        implicitWidth: {
            let most = 0;
            for (let at = 0; at < control.count; at++)
                most = Math.max(most, control.itemAt(at)?.implicitWidth ?? 0);
            return Math.min(most, 2 * callout.implicitWidth);
        }
        implicitHeight: contentHeight
        model: control.contentModel
        interactive: Window.window ? contentHeight + control.topPadding + control.bottomPadding > control.height : false
        clip: true
        currentIndex: control.currentIndex

        T.ScrollIndicator.vertical: ScrollIndicator {}
    }

    background: Callout {
        id: callout

        implicitWidth: 220
        implicitHeight: Look.optionHeight
        target: control.parent
    }

    T.Overlay.modal: Rectangle {
        color: Look.veilColor
    }

    T.Overlay.modeless: Rectangle {
        color: "transparent"
    }
}
