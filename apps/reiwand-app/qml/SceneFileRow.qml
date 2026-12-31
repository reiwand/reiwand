import QtQuick
import io.github.reiwand.app

ListRow {
    id: pick

    required property var modelData
    required property var daemon
    readonly property var field: modelData
    readonly property bool folder: field.kind === "folder"
    readonly property string chosen: String(field.value ?? "")
    readonly property var accept: field.accept ?? []
    readonly property string images: "*.png *.jpg *.jpeg *.webp *.gif *.bmp"
    readonly property string videos: "*.mp4 *.m4v *.webm *.mkv *.mov *.avi *.ogv *.mpg *.mpeg"
    readonly property string sounds: "*.ogg *.opus *.flac *.wav *.mp3"

    signal tuned(string key, var value, var done)

    enabled: field.enabled !== false
    off: !enabled
    kind: "text"
    text: field.label ?? ""
    note: [chosen.split("/").pop(), field.help ?? ""].filter(part => part !== "").join(" · ")
    words: [
        {
            "text": folder ? daemon.tr("Choose a folder…") : daemon.tr("Choose…"),
            "icon": folder ? "folder-open" : "document-open"
        }
    ].concat(chosen !== "" ? [
        {
            "text": daemon.tr("Use the original"),
            "icon": "edit-clear"
        }
    ] : [])
    onWorded: index => index === 0 ? (folder ? folders.open() : files.open()) : tuned(field.key, null, null)

    Chooser {
        id: files

        nameFilters: {
            const images = pick.accept.includes("image");
            const videos = pick.accept.includes("video");
            const both = images && videos ? pick.daemon.tr("Images and videos") + " (" + pick.images + " " + pick.videos + ")" : "";
            const sounds = pick.accept.includes("audio") ? pick.daemon.tr("Sounds") + " (" + pick.sounds + ")" : "";
            return [both, images ? pick.daemon.tr("Images") + " (" + pick.images + ")" : "", videos ? pick.daemon.tr("Videos") + " (" + pick.videos + ")" : "", sounds].filter(f => f !== "");
        }
        onAccepted: pick.tuned(pick.field.key, pick.daemon.path(selectedFile), null)
    }

    Chooser {
        id: folders

        mode: Chooser.Folder
        onAccepted: pick.tuned(pick.field.key, pick.daemon.path(selectedFolder), null)
    }
}
