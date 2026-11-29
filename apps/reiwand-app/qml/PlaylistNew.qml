import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

SmallPanel {
    id: creator

    required property var page

    function start(from) {
        opener = from;
        open();
    }

    title: App.tr("New playlist")
    text: App.tr("Then, on its page, choose what it shows: a provider, your library, a folder or wallpapers chosen by hand.")
    quiet: App.tr("Cancel")
    primary: App.tr("Create")
    primaryIcon: "plus"
    first: name
    onAboutToShow: {
        name.text = "";
    }
    onAccepted: name.text.trim() !== "" && App.act("Create", [name.text.trim(), String(creator.page.query ?? "").trim()], "Playlists1", made => creator && (creator.page.opened = made[0]))

    Column {
        width: parent.width - 2 * parent.padding
        spacing: Look.e2

        QQC2.Label {
            text: App.tr("Name")
        }

        QQC2.TextField {
            id: name

            width: parent.width
        }
    }
}
