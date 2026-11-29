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
    text: App.tr("Leave the search empty to choose its wallpapers by hand.")
    quiet: App.tr("Cancel")
    primary: App.tr("Create")
    primaryIcon: "plus"
    first: name
    onAboutToShow: {
        name.text = "";
        search.text = creator.page.query;
    }
    onAccepted: name.text.trim() !== "" && App.act("Create", [name.text.trim(), search.text.trim()], "Playlists1", made => creator && (creator.page.opened = made[0]))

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

        QQC2.Label {
            text: App.tr("Search")
        }

        QQC2.TextField {
            id: search

            width: parent.width
        }

        Text {
            width: parent.width
            wrapMode: Text.WordWrap
            font.family: Look.textFont
            font.pixelSize: Look.tFoot
            color: Look.mist
            text: App.tr("For example fav:yes")
        }
    }
}
