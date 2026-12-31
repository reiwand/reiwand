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

## How long a change of wallpaper takes

Every time the wallpaper of a screen changes, the service writes one line that says how long it took,
from the request to the first frame that holds the new wallpaper, and where the time went:

```sh
journalctl --user -b -g "wallpaper changed"
```

```
wallpaper changed: output=DP-1 item=01MB6C07VSJZDY1E1FBERECD2H kind=scene total_ms=412 prepare_ms=260 read_ms=38 pictures_ms=190 kept=14 decoded=2 queue_ms=1 build_ms=96 transition_ms=40 frame_ms=15
```

| Field | What it says |
|---|---|
| `output` | The screen. A change on every screen writes one line per screen. |
| `item` | The id of the wallpaper in the library, `-` for a file that is not in it. |
| `kind` | `scene`, `video`, `picture`, `web`, or `color` when no wallpaper could be shown. |
| `total_ms` | From the request to the first frame with the new wallpaper handed to the screen. It is the sum of `prepare_ms`, `queue_ms`, `build_ms`, `transition_ms` and `frame_ms`; each is cut to a whole millisecond, so the sum can be a few short. |
| `prepare_ms` | The service gets the wallpaper ready: it finds it, reads its package and its pictures, checks it and saves the choice. `read_ms` and `pictures_ms` are inside it. |
| `read_ms` | Reading the package (0 for a scene that is still in memory, and for a plain file). |
| `pictures_ms` | Getting the pictures: `kept` of them were taken from the ones kept from before, `decoded` had to be decoded. For a scene it includes reading them from the package. |
| `queue_ms` | Until the drawing thread takes the new wallpaper. |
| `build_ms` | A scene is built and its first frame drawn; a picture is sent to the graphics card. Close to 0 for a video and a web page, which load during `transition_ms`. |
| `transition_ms` | Until the transition starts: a video or a web page gives its first frame, a transition of the scene gets ready. `none` when the change has no transition. |
| `frame_ms` | Until that first frame is drawn and handed to the screen. |

The times are whole milliseconds. A change that a newer one replaces before it shows, and one that
changes nothing on the screen, write no line. A screen that is covered or turned off writes its line
when it draws again, so its total can be long. The line is written at the normal level of the log:
nothing has to be turned on.

## Sharing a log

A log can hold the paths of your files and the names of your wallpapers and lists. Read it before you
paste it anywhere, and remove what you do not want to share.
