import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QQC2.Button {
    id: turn

    required property var page
    required property var size
    required property string picture

    function steps() {
        return [
            {
                "set": {
                    "pointer": "/manifest/entry",
                    "value": "scene.json"
                }
            },
            {
                "set": {
                    "pointer": "/manifest/kind",
                    "value": "scene"
                }
            },
            {
                "add": {
                    "pointer": "/scene",
                    "value": {
                        "canvas": {
                            "size": turn.size
                        },
                        "assets": {
                            "picture": {
                                "path": turn.picture
                            }
                        }
                    }
                }
            },
            {
                "add_layer": {
                    "kind": "image",
                    "source": "picture"
                }
            }
        ];
    }

    text: App.tr("Turn into a scene")
    icon.name: "stack"
    onClicked: {
        const folder = page.folder;
        page.run("steps", steps());
        if (page.editor.error === "")
            page.editor.save();
        if (page.editor.error === "")
            App.compose(folder, "", "");
    }
}
