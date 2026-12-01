# Where the logs are

When something fails, the app and the tray say it in a short sentence and point to the log. The
service of Reiwand, `reiwandd`, writes there what really happened. Its log is kept by the journal of
your user session, so you read it with `journalctl --user`; it needs no root.

## AppImage

The install sets the service up as a user unit, `reiwandd.service`:

```sh
journalctl --user -u reiwandd            # the whole log of the service
journalctl --user -u reiwandd -b         # since the computer started
journalctl --user -u reiwandd -f         # follow it while you try again
systemctl --user status reiwandd         # whether it runs, with its last lines
```

When the session bus starts the service before the unit does (the tray or the app asked for it), the
bus hands it to the same unit, so the log is the same.

## Flatpak

A Flatpak has no unit: the session bus starts the service inside the sandbox when something asks for
it. Its lines then go to the journal under the bus or under `flatpak`, not under `reiwandd`. Every line
of the service names where it comes from (`reiwandd::…` or `reiwand_…`), so search for that word:

```sh
journalctl --user -b -g reiwand          # the lines of Reiwand since the computer started
journalctl --user -f -g reiwand          # follow them while you try again
```

## Everything at once

`journalctl --user -e` jumps to the end of the whole log of your session: the service, the app and
the tray together, in the order they happened. It is the command the app names in its error notices.

## Lines that read "blob data"

The service colors its lines, and `journalctl` may then show `[… blob data]` instead of the text. Add
`--all` (or `-a`) to any of the commands above to see them in full.

## Sharing a log

A log can hold the paths of your files and the names of your wallpapers and lists. Read it before you
paste it anywhere, and remove what you do not want to share.
