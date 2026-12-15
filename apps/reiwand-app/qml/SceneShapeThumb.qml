import QtQuick
import org.kde.kirigami as Kirigami
import io.github.reiwand.app

Canvas {
    id: thumb

    required property string kind
    required property var value

    function num(v, fallback) {
        return typeof v === "number" && isFinite(v) ? v : fallback;
    }

    function pair(v, fallback) {
        return Array.isArray(v) && v.length === 2 ? [num(v[0], fallback[0]), num(v[1], fallback[1])] : fallback;
    }

    function corners(count, outer, inner) {
        const list = [];
        for (let i = 0; i < count * (inner === null ? 1 : 2); i++) {
            const deep = inner !== null && i % 2 === 1;
            const a = -Math.PI / 2 + i * Math.PI * 2 / (inner === null ? count : count * 2);
            list.push([Math.cos(a) * (deep ? outer * inner : outer), Math.sin(a) * (deep ? outer * inner : outer)]);
        }
        return list;
    }

    implicitWidth: Look.e7
    implicitHeight: Look.e7
    Accessible.role: Accessible.Graphic
    Accessible.name: App.tr("How the shape looks")
    onValueChanged: requestPaint()
    onKindChanged: requestPaint()
    onPaint: {
        const ctx = getContext("2d"), v = value ?? {}, half = Math.min(width, height) / 2 - 2;
        ctx.reset();
        ctx.translate(width / 2, height / 2);
        ctx.strokeStyle = Kirigami.Theme.highlightColor;
        ctx.fillStyle = Kirigami.Theme.highlightColor;
        ctx.fillRule = Qt.OddEvenFill;
        ctx.lineWidth = 1.5;
        ctx.beginPath();
        if (kind === "line") {
            const to = pair(v.to, [100, 0]), k = half * 2 / Math.max(Math.abs(to[0]), Math.abs(to[1]), 1);
            ctx.lineWidth = Math.max(1, Math.min(half, num(v.width, 4) * k));
            ctx.moveTo(-to[0] * k / 2, -to[1] * k / 2);
            ctx.lineTo(to[0] * k / 2, to[1] * k / 2);
            ctx.stroke();
            return;
        }
        if (kind === "polygon" || kind === "star") {
            const count = Math.max(kind === "star" ? 2 : 3, Math.round(num(kind === "star" ? v.points : v.sides, 5)));
            corners(count, half, kind === "star" ? Math.min(1, Math.max(0.01, num(v.inner, 0.5))) : null).forEach((p, i) => i ? ctx.lineTo(p[0], p[1]) : ctx.moveTo(p[0], p[1]));
            ctx.closePath();
        } else {
            const size = pair(v.size, [100, 100]), k = half * 2 / Math.max(size[0], size[1], 1);
            const w = size[0] * k, h = size[1] * k;
            if (kind === "rect")
                ctx.roundedRect(-w / 2, -h / 2, w, h, Math.min(num(v.radius, 0) * k, w / 2, h / 2), Math.min(num(v.radius, 0) * k, w / 2, h / 2));
            else
                ctx.ellipse(-w / 2, -h / 2, w, h);
            if (kind === "ring") {
                const band = Math.min(num(v.width, 10) * k, w / 2, h / 2);
                ctx.ellipse(-w / 2 + band, -h / 2 + band, w - 2 * band, h - 2 * band);
            }
        }
        ctx.globalAlpha = 0.35;
        ctx.fill();
        ctx.globalAlpha = 1;
        ctx.stroke();
    }
}
