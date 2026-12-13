import QtQuick
import QtQuick.Layouts
import QtQuick.Controls as QQC2
import io.github.reiwand.app

ColumnLayout {
    id: chips

    property var keys: []
    property string query: ""
    property var tags: []
    property var kinds: []
    readonly property var terms: split(query)
    readonly property var groups: [
        {
            "title": App.tr("Type"),
            "options": keys.includes("kind") ? kinds.map(kind => ["kind:" + kind, kindName(kind)]) : []
        },
        {
            "title": App.tr("Tags"),
            "options": keys.includes("tag") ? tags.map(tag => ["tag:" + quoted(tag.name), Labels.tag(tag.name)]) : []
        },
        {
            "title": App.tr("Only"),
            "options": [["rating:>=4", App.tr("4 stars or more")], ["orient:landscape", App.tr("Horizontal")], ["orient:portrait", App.tr("Vertical")], ["res:4k", App.tr("4K or more")]].filter(option => keys.includes(option[0].split(":")[0]))
        }
    ].filter(group => group.options.length > 0)
    readonly property var known: groups.reduce((all, group) => all.concat(group.options), [])

    signal picked(string query)

    function split(text) {
        return String(text).match(/\S+:\x22[^\x22]*\x22|\S+/g) ?? [];
    }

    function quoted(name) {
        return /\s/.test(name) ? "\u0022" + name.replace(/\x22/g, "") + "\u0022" : name;
    }

    function kindName(kind) {
        return ({
                "package": App.tr("Packages"),
                "assets": App.tr("Assets"),
                "image": App.tr("Pictures"),
                "video": App.tr("Videos"),
                "scene": App.tr("Scenes"),
                "web": App.tr("Web")
            })[kind] ?? kind;
    }

    function label(term) {
        const found = known.find(option => option[0] === term);
        return found ? found[1] : term.startsWith("tag:") ? Labels.tag(term.slice(4).replace(/\x22/g, "")) : term;
    }

    function normalized(list) {
        const rank = term => {
            const at = known.findIndex(option => option[0] === term);
            return at < 0 ? known.length : at;
        };
        return list.filter((term, at) => list.indexOf(term) === at).sort((a, b) => rank(a) - rank(b)).join(" ");
    }

    function toggle(term) {
        const key = term.split(":")[0];
        const single = key === "kind" || key === "orient";
        const kept = terms.filter(other => other !== term && !(single && other.split(":")[0] === key));
        picked(normalized(terms.includes(term) ? kept : kept.concat([term])));
    }

    function drop(term) {
        picked(normalized(terms.filter(other => other !== term)));
    }

    spacing: Look.e2

    Repeater {
        model: chips.groups

        delegate: ColumnLayout {
            id: group

            required property var modelData

            Layout.fillWidth: true
            spacing: Look.e1

            Text {
                text: group.modelData.title
                font.family: Look.textFont
                font.pixelSize: Look.tFoot
                color: Look.mist
            }

            Flow {
                Layout.fillWidth: true
                spacing: Look.e2

                Repeater {
                    model: group.modelData.options

                    delegate: QQC2.Button {
                        required property var modelData

                        text: modelData[1]
                        checkable: true
                        checked: chips.terms.includes(modelData[0])
                        icon.name: checked ? "check" : ""
                        onClicked: chips.toggle(modelData[0])
                    }
                }
            }
        }
    }
}
