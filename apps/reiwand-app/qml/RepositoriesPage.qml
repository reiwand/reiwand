import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Kirigami.ScrollablePage {
    id: page

    property var repos: []
    property string error
    property var accounts: []
    readonly property bool examples: repos.some(r => r.bundled)
    readonly property alias link: link
    readonly property alias list: list

    function load() {
        App.query("List", [], "Repos1", reply => {
            if (!page)
                return;
            page.repos = reply.repos;
            page.error = "";
        }, error => page && (page.error = Faults.said(error)));
        App.query("List", [], "Accounts1", reply => page && (page.accounts = reply.accounts), () => page && (page.accounts = []));
    }

    function accountOf(repo) {
        const clean = url => String(url).replace(/\/+$/, "");
        const found = accounts.find(a => a.repos.some(r => r.repo_id === repo.repo_id || clean(r.url) === clean(repo.url)));
        return found ? found.label || found.user : "";
    }

    function offer(url) {
        adder.offer(url);
    }

    function name(repo) {
        return repo.bundled ? App.tr("Examples") : repo.name || repo.repo_id.slice(0, 8);
    }

    function exercise() {
        Qt.createComponent("RepositoriesCheck.qml").createObject(page, {
            "page": page
        }).exercise();
    }

    title: App.tr("Repositories")
    padding: 0
    header: PrivateLine {}
    Component.onCompleted: load()
    actions: [
        Kirigami.Action {
            text: App.tr("Check for news")
            icon.name: "arrows-clockwise"
            enabled: page.repos.length > 0 && !App.cut
            onTriggered: App.act("Refresh", [""], "Repos1")
        },
        Kirigami.Action {
            text: App.tr("Back to Explore")
            icon.name: "arrow-left"
            onTriggered: applicationWindow().showPage(4)
        }
    ]

    Connections {
        target: App.backend

        function onChanged(topic) {
            if (topic === "repos" || topic === "accounts")
                page.load();
        }
    }

    RepoAddLink {
        id: adder

        opener: link
    }

    ListRows {
        ListRow {
            id: link

            text: App.tr("Add a repository")
            kind: "page"
            enabled: !App.cut
            explain: App.tr("Paste the address of a repository of yours or someone else's")
            onOpened: adder.open()
        }

        Section {
            text: App.tr("Your repositories")
        }

        StatusLine {
            visible: page.error !== ""
            text: page.error
            tone: "coral"
            icon: "warning"
        }

        Repeater {
            id: list

            model: page.repos

            RepoDetails {
                required property var modelData

                width: parent.width
                repo: modelData
                account: page.accountOf(modelData)
                name: page.name(modelData)
            }
        }

        ListRow {
            visible: !page.examples
            text: App.tr("Add the examples again")
            kind: "page"
            note: App.tr("The wallpapers that come with the app")
            explain: App.tr("Brings back the bundled examples. They need no connection.")
            onOpened: App.addExamples(text => page && applicationWindow().showPassiveNotification(text, "long"))
        }
    }
}
