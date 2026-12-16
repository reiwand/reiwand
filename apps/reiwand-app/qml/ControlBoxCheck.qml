import QtQuick
import io.github.reiwand.app

QtObject {
    function must(ok, text) {
        if (!ok)
            throw new Error("a button of a group: " + text);
    }

    function buttons(item, out) {
        if (item.fill !== undefined && item.glyph !== undefined && item.lights !== undefined && item.visible)
            out.push(item);
        for (const child of item.children)
            buttons(child, out);
        return out;
    }

    function exercise(root) {
        const found = buttons(root, []);
        must(found.length > 0, "no button group on the page to measure");
        for (const button of found) {
            const name = button.text || button.tip || button.icon;
            const box = button.fill.mapToItem(button, 0, 0);
            must(box.x >= 0 && box.y >= Look.line - 0.5 && box.x + button.fill.width <= button.width + 0.5 && box.y + button.fill.height <= button.height - Look.line + 0.5, name + ": its fill leaves the group, " + [box.x, box.y, button.fill.width, button.fill.height].join(", "));
            must((button.first || button.fill.topLeftRadius === 0) && (button.last || button.fill.topRightRadius === 0), name + ": a fill rounds a corner inside the group");
            if (button.text !== "" || !button.glyph.visible)
                continue;
            const at = button.glyph.mapToItem(button.fill, button.glyph.width / 2, button.glyph.height / 2);
            must(Math.abs(at.x - button.fill.width / 2) <= 1 && Math.abs(at.y - button.fill.height / 2) <= 1, name + ": its icon is off the centre by " + [at.x - button.fill.width / 2, at.y - button.fill.height / 2].join(", "));
        }
    }
}
