import QtQuick
import io.github.reiwand.app

ListRow {
    id: row

    required property var host
    readonly property var fits: App.schema.fits ?? []
    readonly property string own: host.details?.own_fit ?? ""

    kind: "choice"
    text: App.tr("How it fits")
    note: App.tr("How it fills a screen of another shape")
    options: [App.tr("As the screen")].concat(fits.map(name => App.value(name)))
    current: own === "" ? 0 : fits.indexOf(own) + 1
    onChosen: index => App.act("SetFit", [[row.host.uid], index === 0 ? "none" : row.fits[index - 1]], "Library1")
}
