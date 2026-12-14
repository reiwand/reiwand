import QtQuick
import io.github.reiwand.app

Column {
    id: board

    required property var status
    required property var target
    required property var targets
    property var strip: null
    readonly property var places: status.places ?? ({})
    readonly property string value: String(places[target.key] ?? "")
    readonly property bool dark: value === "off"
    readonly property bool framed: parse(value) !== null
    readonly property bool zone: target.zone >= 0
    readonly property var rect: parse(value) ?? ({
            "x": 0,
            "y": 0,
            "w": 1,
            "h": 1,
            "flow": "right"
        })
    readonly property var flows: [
        {
            "value": "right",
            "text": App.tr("Lights run left to right")
        },
        {
            "value": "left",
            "text": App.tr("Lights run right to left")
        },
        {
            "value": "down",
            "text": App.tr("Lights run top to bottom")
        },
        {
            "value": "up",
            "text": App.tr("Lights run bottom to top")
        }
    ]

    signal saved
    signal failed(var error)
    signal tried

    function parse(text) {
        const parts = text.split(" ");
        if (parts.length < 4)
            return null;
        return {
            "x": Number(parts[0]),
            "y": Number(parts[1]),
            "w": Number(parts[2]),
            "h": Number(parts[3]),
            "flow": parts[4] ?? "right"
        };
    }

    function save(text) {
        App.act("SetOption", ["rgb.place." + target.key, text], "Daemon1", () => board && board.saved(), error => board && board.failed(error));
    }

    function put(x, y, w, h, flow) {
        const clamp = v => Math.round(Math.min(1, Math.max(0, v)) * 1000) / 1000;
        const width = clamp(Math.max(0.02, w)), height = clamp(Math.max(0.02, h));
        save([clamp(Math.min(x, 1 - width)), clamp(Math.min(y, 1 - height)), width, height, flow].join(" "));
    }

    spacing: Look.e2

    Timer {
        interval: 500
        repeat: true
        running: board.visible && placing.open && !!board.status.source
        onTriggered: App.query("GetStrip", [board.status.source], "Rgb1", reply => board && (board.strip = reply), () => board && (board.strip = null))
    }

    ListRow {
        text: board.zone ? board.target.text : board.target.name
        note: board.target.note
        value: board.dark ? (board.zone ? App.tr("Dark") : App.tr("Own mode")) : board.framed ? App.tr("Part") : App.tr("Whole picture")
        explain: board.dark ? (board.zone ? App.tr("This zone stays dark while the rest of the device follows the wallpaper.") : App.tr("This device keeps its own mode and gets no colors.")) : ""
        words: board.zone ? [
            {
                "text": App.tr("Leave dark"),
                "off": board.dark,
                "reason": App.tr("It is dark already")
            },
            {
                "text": App.tr("Whole picture"),
                "off": !board.framed && !board.dark,
                "reason": App.tr("It takes the whole picture already")
            }
        ] : [
            {
                "text": App.tr("Try"),
                "off": board.status.testing === true || board.dark,
                "reason": board.dark ? App.tr("It keeps its own mode") : App.tr("A test is running")
            },
            {
                "text": App.tr("Leave alone"),
                "off": board.dark,
                "reason": App.tr("It keeps its own mode")
            },
            {
                "text": App.tr("Whole picture"),
                "off": !board.framed && !board.dark,
                "reason": App.tr("It takes the whole picture already")
            }
        ]
        onWorded: index => {
            const word = (board.zone ? ["dark", "none"] : ["try", "dark", "none"])[index];
            if (word === "try")
                board.tried();
            else
                board.save(word === "dark" ? "off" : "none");
        }
    }

    ListRow {
        id: placing

        text: App.tr("Place on the picture")
        note: board.dark ? (board.zone ? App.tr("It stays dark") : App.tr("It keeps its own mode")) : ""
        kind: "expand"
        off: board.dark
    }

    Loader {
        active: placing.open && !board.dark
        visible: active

        sourceComponent: Column {
            spacing: Look.e2

            Item {
                width: Look.rowsWidth
                height: picture.height

                RgbPicture {
                    id: picture

                    x: Look.rowSide
                    board: board
                }
            }

            ListRow {
                text: App.tr("Direction of the lights")
                kind: "choice"
                options: board.flows.map(f => f.text)
                current: Math.max(0, board.flows.findIndex(f => f.value === board.rect.flow))
                onChosen: index => board.put(board.rect.x, board.rect.y, board.rect.w, board.rect.h, board.flows[index].value)
            }
        }
    }
}
