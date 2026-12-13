import QtQuick
import io.github.reiwand.app

SearchBox {
    id: search

    required property var owner

    placeholder: App.tr("Search a setting")
    text: owner.query
    onTextChanged: owner.query !== text && (owner.query = text)
    onAccepted: {
        if (owner.found.hits.length === 0)
            return owner.found.enter();
        owner.reach(owner.found.hits[0]);
        text = "";
    }
    Component.onCompleted: owner.unsearch = () => {
        if (owner.query === "")
            return false;
        text = "";
        search.forceActiveFocus(Qt.ShortcutFocusReason);
        return true;
    }
    Keys.onDownPressed: owner.found.enter()
    Keys.onEscapePressed: event => {
        if (text === "") {
            event.accepted = false;
            return;
        }
        text = "";
    }
}
