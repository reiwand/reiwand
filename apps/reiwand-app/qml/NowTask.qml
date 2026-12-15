import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

Column {
    id: tasks

    property var dismissed: []
    property var page
    property var was: null
    property real room: parent && parent.room !== undefined ? parent.room : 0
    readonly property var all: pick(App.jobs)
    readonly property var shown: rows(all)
    readonly property int more: all.length - shown.length

    function rows(jobs) {
        return jobs.slice(0, 4);
    }

    function pick(jobs) {
        return jobs.filter(job => job.kind !== "layers").filter(job => job.state === "queued" || job.state === "running" || (job.state === "failed" && dismissed.indexOf(job.id) < 0 && !jobs.some(later => later.id > job.id && later.kind === job.kind && later.target === job.target)));
    }

    spacing: Look.e1
    visible: shown.length > 0
    onPageChanged: {
        if (was)
            dismissed = dismissed.concat(shown.filter(job => job.state === "failed").map(job => job.id));
        was = page;
    }

    Repeater {
        model: tasks.shown

        delegate: Row {
            id: task

            required property var modelData
            readonly property bool failed: modelData.state === "failed"
            readonly property string what: modelData.kind === "analyze" ? App.tr("Making the thumbnails") : Labels.value(modelData.kind)
            readonly property bool synced: modelData.kind === "provider_sync"
            readonly property string said: !modelData.error ? "" : synced ? Faults.source(modelData.target, modelData.error.message ?? "") : Faults.said(modelData.error)
            readonly property bool unreachable: ["account", "upload"].includes(modelData.kind) && Publishing.upload(said) === "red"

            anchors.right: parent ? parent.right : undefined
            spacing: Look.e2

            StatusLine {
                anchors.verticalCenter: parent.verticalCenter
                wrap: tasks.room > 0 ? tasks.room - button.implicitWidth - task.spacing - (again.visible ? again.implicitWidth + task.spacing : 0) : 0
                align: Text.AlignRight
                icon: task.failed ? "warning-circle" : "images"
                tone: task.failed ? "coral" : ""
                text: task.failed ? task.what + ": " + (task.unreachable ? App.tr("Could not reach the server. Check its address and that it is on, then try again.") : task.said || App.tr("The job failed without giving a reason")) : task.modelData.total > 0 ? App.tr("%1: %2 of %3", task.what, task.modelData.done, task.modelData.total) : task.what
            }

            QQC2.Button {
                id: again

                anchors.verticalCenter: parent.verticalCenter
                visible: task.failed && task.synced
                flat: true
                text: App.tr("Try again")
                icon.name: "arrows-clockwise"
                onClicked: {
                    tasks.dismissed = tasks.dismissed.concat([task.modelData.id]);
                    App.act("Sync", [task.modelData.target], "Providers1");
                }
            }

            QQC2.Button {
                id: button

                anchors.verticalCenter: parent.verticalCenter
                flat: true
                text: task.failed ? App.tr("Close") : App.tr("Cancel")
                onClicked: task.failed ? tasks.dismissed = tasks.dismissed.concat([task.modelData.id]) : App.act("CancelJob", [task.modelData.id])
            }
        }
    }

    StatusLine {
        anchors.right: parent ? parent.right : undefined
        visible: tasks.more > 0
        icon: "images"
        text: App.tr("%1 more", tasks.more)
    }
}
