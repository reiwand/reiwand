import QtQuick
import io.github.reiwand.app

Item {
    id: asking

    required property var host
    property var asked: ({})
    readonly property var open: Permissions.open(host.inputs)
    readonly property alias question: question

    onOpenChanged: {
        if (question.opened && (!open || open.scene !== question.scene || open.key !== question.key)) {
            delete asked[question.scene + "/" + question.key + "/" + question.inputs.join(",")];
            question.close();
        }
        if (!open || asked[open.scene + "/" + open.key + "/" + open.inputs.join(",")])
            return;
        asked[open.scene + "/" + open.key + "/" + open.inputs.join(",")] = true;
        question.ask(open.scene, open.key, open.name, open.inputs);
    }

    PermissionsQuestion {
        id: question

        x: parent ? Math.round((parent.width - width) / 2) : 0
        y: parent ? Math.round(parent.height / 6) : 0
        onAnswered: (allow, deny) => {
            if (deny.length > 0)
                applicationWindow().showPassiveNotification(App.tr("“%1” plays without what you left out. You can allow it in its options, under More.", question.name));
        }
    }
}
