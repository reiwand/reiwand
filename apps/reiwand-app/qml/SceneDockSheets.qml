import QtQuick
import io.github.reiwand.app

Item {
    id: sheets

    required property var area

    SceneLazyUnit {
        area: sheets.area
        unit: "sheet"

        SceneSheet {
            anchors.fill: parent
            page: sheets.area.page
        }
    }

    SceneLazyUnit {
        area: sheets.area
        unit: "texts"

        SceneTextsPanel {
            anchors.fill: parent
            page: sheets.area.page
        }
    }

    SceneLazyUnit {
        area: sheets.area
        unit: "cover"

        SceneCoverPanel {
            anchors.fill: parent
            page: sheets.area.page
        }
    }

    SceneLazyUnit {
        area: sheets.area
        unit: "review"

        SceneReviewPanel {
            anchors.fill: parent
            page: sheets.area.page
        }
    }
}
