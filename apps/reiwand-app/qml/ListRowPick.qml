import QtQuick
import io.github.reiwand.app

// The options of a choice row, in sight once the row is opened. Moving through them applies
// nothing; choosing one does.
OptionMenu {
    id: pick

    required property Item row

    title: row.text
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
