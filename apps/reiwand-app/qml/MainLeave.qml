import QtQuick
import io.github.reiwand.app

Timer {
    id: leaving

    required property var host

    function begin() {
        host.showPassiveNotification(App.tr("Going back to %1…", host.backWord), "short");
        restart();
    }

    interval: 50
    onTriggered: {
        if (host.pageStack.currentItem)
            host.pageStack.currentItem.visible = false;
        host.showPage(host.from);
        host.hidePassiveNotification();
    }
}
