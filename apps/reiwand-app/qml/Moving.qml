import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

AnimatedImage {
    id: moving

    property real corner: Look.radius

    cache: false
    fillMode: Image.PreserveAspectCrop
    layer.enabled: visible && corner > 0 && GraphicsInfo.api !== GraphicsInfo.Software && GraphicsInfo.api !== GraphicsInfo.Unknown
    layer.effect: Kirigami.ShadowedTexture {
        color: "transparent"
        radius: moving.corner
    }
}
