import QtQuick
import io.github.reiwand.app

ListRow {
    id: quality

    required property string uid
    property var outputs: App.state.outputs ?? {}
    property var settings: App.state.options ?? {}
    property var names: App.outputs
    readonly property string screen: names.find(name => (quality.outputs[name] ?? {}).item === quality.uid) ?? ""
    readonly property var words: SettingsWords.quality(names.length > 1, screen, outputs[screen] ?? {}, settings)

    visible: screen !== ""
    kind: "choice"
    text: App.tr("Quality of this scene")
    note: names.length > 1 ? App.tr("Of %1, for every scene on it", App.screen(screen, names)) : App.tr("Of the screen, for every scene")
    options: words.words
    current: Math.max(0, words.current)
    onChosen: index => App.act("SetOption", [words.key, words.values[index]])
}
