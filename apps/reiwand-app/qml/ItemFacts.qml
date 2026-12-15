import QtQuick
import QtQuick.Layouts
import io.github.reiwand.app

ColumnLayout {
    id: facts

    required property var host
    readonly property var pkg: host.pkg
    readonly property var about: host.details.about ?? {}
    readonly property var kin: pkg?.facets ?? []
    readonly property var made: kin.filter(p => ["desktop", "android"].includes(p))
    readonly property var platforms: about.platforms ?? []
    readonly property var refused: host.item.error ? about.refused ?? [] : []
    readonly property string problem: host.item.missing ? App.tr("The file is missing") : platforms.length > 0 && !platforms.includes("desktop") && !!host.item.error ? App.tr("This package is made for %1 only", platforms.map(Labels.value).join(", ")) : refused.length > 0 ? App.tr("This package needs a newer version of Reiwand: it %1", refused.map(Labels.feature).join(", ")) : host.item.error ?? ""
    readonly property var installed: host.details.installed ?? null
    readonly property bool bundled: host.bundled || String(host.item.path ?? "").includes("/reiwand/examples/")
    readonly property var credit: host.credit ?? null
    readonly property var rows: [
        {
            "label": App.tr("Kind"),
            "text": [Labels.value(host.item.package?.kind === "scene" ? "scene" : host.item.kind), host.item.width ? host.item.width + "×" + host.item.height : ""].filter(t => t).join(" · ")
        },
        {
            "label": App.tr("Works fully on"),
            "text": !pkg ? "" : made.length ? made.map(Labels.value).join(", ") : App.tr("It does not work fully on any device yet")
        },
        {
            "label": App.tr("Compute shaders"),
            "text": kin.includes("compute") && App.state.compute === false ? App.tr("It needs compute shaders, which the graphics of this computer lack or run in software, so it may draw slowly or leave parts out.") : "",
            "tone": "amber"
        },
        {
            "label": App.tr("Version"),
            "text": host.item.package ? [host.item.package.version, host.item.package.license].join(" · ") : ""
        },
        {
            "label": App.tr("Installed from"),
            "text": bundled ? App.tr("Included with Reiwand") : installed ? [host.repo || installed.repo_id.slice(0, 8), installed.signer ? App.tr("signed by %1", installed.signer) : ""].filter(t => t).join(" · ") : !!host.item.package && !host.item.source ? App.tr("Local · Unverified signature") : ""
        },
        {
            "label": App.tr("Revoked"),
            "text": host.details.revoked ? Labels.value(host.details.revoked) : "",
            "tone": "coral"
        },
        {
            "label": App.tr("Credit"),
            "text": credit ? [credit.title, credit.attribution, credit.license, credit.link].filter(t => t).join(" · ") : ""
        },
        {
            "label": App.tr("Audience"),
            "text": !about.content ? "" : [Labels.value(about.content), words(about.descriptors)].filter(t => t).join(" · ")
        },
        {
            "label": App.tr("Origin"),
            "text": !about.origin ? "" : [Labels.value(about.origin)].concat(works, about.provider ?? [], about.source_url ?? []).join(" · ")
        },
        {
            "label": App.tr("Authors"),
            "text": Names.authors(about.authors, host.bundled)
        },
        {
            "label": App.tr("Credits"),
            "text": (about.credits ?? []).map(c => c.paths.join(", ") + ": " + c.attribution + " (" + c.license + ")" + (c.source ? " · " + c.source : "")).join(" · ")
        },
        {
            "label": App.tr("Uses"),
            "text": first((about.inputs ?? []).map(Labels.value).concat((about.features ?? []).map(f => Labels.uses(f.name))).join(", "))
        },
        {
            "label": App.tr("Made for"),
            "text": words(about.platforms)
        },
        {
            "label": App.tr("Needs packages"),
            "text": (about.packages ?? []).join(", ")
        },
        {
            "label": App.tr("Languages"),
            "text": (about.languages ?? []).length > 1 ? about.languages.map(ManifestWords.language).join(", ") : ""
        },
        {
            "label": App.tr("What's new"),
            "text": plain(about.changes)
        }
    ]
    readonly property var works: (about.derived_from ?? []).map(w => w.title ? App.tr("%1 by %2", w.title, w.author) : w.author)

    function words(list) {
        return (list ?? []).map(Labels.value).join(", ");
    }

    function first(text) {
        return text.charAt(0).toLocaleUpperCase() + text.slice(1);
    }

    function plain(text) {
        return String(text ?? "").replace(/<[^>]*>/g, "");
    }

    spacing: Look.e2

    Repeater {
        model: facts.rows.filter(r => r.text !== "")

        delegate: ListRow {
            required property var modelData
            readonly property bool lengthy: modelData.text.length > 28

            Layout.fillWidth: true
            kind: "text"
            text: modelData.label
            value: lengthy ? "" : modelData.text
            note: lengthy ? modelData.text : ""
            noteTone: modelData.tone ?? ""
        }
    }
}
