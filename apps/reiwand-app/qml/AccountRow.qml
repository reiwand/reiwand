import QtQuick
import io.github.reiwand.app

Column {
    id: details

    required property var account
    property string repos
    property string code
    property string link
    readonly property string host: String(account.server).replace(/^[a-z]+:\/\//i, "").replace(/\/+$/, "")
    readonly property alias row: row
    readonly property alias session: session
    readonly property alias remove: remove
    readonly property alias remover: remover
    readonly property alias repoList: repoList

    function again() {
        const first = account.repos.length > 0 ? account.repos[0].url : account.server;
        App.query("SignIn", [first], "Accounts1", result => {
            if (!details)
                return;
            details.code = result[0];
            details.link = result[1];
        }, failure => details && applicationWindow().showPassiveNotification(Faults.said(failure), "long"));
    }

    spacing: Look.e3
    Component.onCompleted: row.open = row.open || account.pending

    ListRow {
        id: row

        width: parent.width
        text: App.tr("%1 at %2", details.account.user, details.host)
        kind: "expand"
        note: details.repos !== "" ? details.repos : App.tr("Not linked to a repository")
        status: details.account.pending ? App.tr("Sign in again") : App.tr("Signed in")
        statusTone: details.account.pending ? "amber" : "sprout"
    }

    Column {
        visible: row.open
        leftPadding: Look.e5
        spacing: Look.e2

        ListRow {
            width: details.width - Look.e5
            text: App.tr("Server")
            value: details.host
        }

        ListRow {
            width: details.width - Look.e5
            text: App.tr("User")
            value: details.account.user
        }

        ListRow {
            width: details.width - Look.e5
            text: App.tr("Used for")
            value: details.account.repos.length > 0 ? details.repos : App.tr("No repository yet")
        }

        ListRow {
            visible: details.code !== ""
            width: details.width - Look.e5
            text: App.tr("Code")
            value: details.code
            note: App.tr("Open %1 and enter this code", details.host)
        }

        Repeater {
            id: repoList

            model: details.account.pending ? [] : details.account.repos

            Loader {
                required property var modelData

                active: row.open
                width: details.width - Look.e5

                sourceComponent: AccountRepo {
                    address: modelData.url
                }
            }
        }

        ListRow {
            id: session

            width: details.width - Look.e5
            text: App.tr("Session")
            value: details.account.pending ? App.tr("Signed out") : App.tr("Signed in")
            note: details.account.pending ? App.tr("Already signed out") : ""
            words: [
                {
                    "text": details.code !== "" ? App.tr("Open in the browser") : App.tr("Sign in again")
                },
                {
                    "text": App.tr("Sign out"),
                    "off": details.account.pending === true,
                    "reason": App.tr("Already signed out")
                }
            ]
            onWorded: index => {
                if (index === 0)
                    details.code !== "" ? Qt.openUrlExternally(details.link) : details.again();
                else if (!details.account.pending)
                    App.act("SignOut", [details.account.id], "Accounts1");
            }
        }

        ListRow {
            id: remove

            width: details.width - Look.e5
            text: App.tr("Remove the account")
            words: [
                {
                    "text": App.tr("Remove…"),
                    "tone": "coral"
                }
            ]
            onWorded: remover.open()
        }
    }

    SmallPanel {
        id: remover

        opener: remove
        title: App.tr("Remove the account of %1?", details.account.user)
        text: App.tr("Its saved access is deleted and its repositories stop using it. The wallpapers you installed stay.")
        primary: App.tr("Remove")
        primaryIcon: "trash"
        destructive: true
        onAccepted: App.act("Remove", [details.account.id], "Accounts1")
    }
}
