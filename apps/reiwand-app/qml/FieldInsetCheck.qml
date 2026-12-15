import QtQuick
import QtQuick.Controls as QQC2
import io.github.reiwand.app

QtObject {
    function must(ok, text) {
        if (!ok)
            throw new Error("a button or icon inside a field touches its edge: " + text);
    }

    function fields(item, out) {
        if (item.ends !== undefined && item.endInset !== undefined && item.visible)
            out.push(item);
        for (const child of item.children)
            fields(child, out);
        return out;
    }

    function parts(item, out) {
        for (const child of item.children) {
            if (child.text !== undefined)
                out.push(child);
            else
                parts(child, out);
        }
        return out;
    }

    function exercise(root) {
        const found = fields(root, []);
        must(found.length > 0, "no search field on the page to measure");
        for (const field of found)
            for (const part of parts(field.ends, [])) {
                if (!part.visible)
                    continue;
                const at = part.mapToItem(field, 0, 0);
                const right = field.width - at.x - part.width;
                const name = (part.text ?? part.objectName ?? "a part") + " in " + (field.placeholder ?? "a field");
                must(right >= Look.e1 - 0.5 && at.y >= Look.e1 - 0.5 && field.height - at.y - part.height >= Look.e1 - 0.5, name + ": " + [right, at.y].join(", "));
                if (part instanceof QQC2.AbstractButton && part.display === QQC2.AbstractButton.IconOnly)
                    must(Math.abs(right + (part.width - Look.icon) / 2 - Look.searchSide) <= 1, name + ": its icon sits " + (right + (part.width - Look.icon) / 2) + " from the edge, the glass " + Look.searchSide);
            }
    }
}
