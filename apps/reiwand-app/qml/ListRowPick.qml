import QtQuick
import io.github.reiwand.app

OptionMenu {
    id: pick

    required property Item row

    title: row.text
    choosing: true
    options: row.options.map((text, at) => ({
                "text": text,
                "current": at === pick.row.current
            }))
    onChosen: index => {
        if (index === row.current)
            return;
        row.current = index;
        row.chosen(index);
    }
}
