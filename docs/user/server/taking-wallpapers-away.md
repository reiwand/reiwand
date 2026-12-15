# Taking a wallpaper away

Authors, moderators and administrators can take a package away from a server, each in a different
way. This page covers withdrawing, hiding and deleting packages, and deleting a whole repository.

## The Manage section

The page of a package has a *Manage* section for whoever may act on it.

| Who | Action | Effect |
|-----|--------|--------|
| **Its author** | *Withdraw this wallpaper for good* | Every version leaves the repository and its files are deleted |
| **Moderators** | *Withdraw from the catalog* | Hides it, with a reason the author sees; *Return to the catalog* undoes it |
| **Moderators** | *Withdraw from the repository* | Revokes every published version, with a statement the author sees |
| **Administrators** | *Delete this wallpaper* | Revokes every version and deletes its files and its votes |

## Withdrawing as the author

*Withdraw this wallpaper for good* asks first. Once confirmed:

- every version leaves the repository,
- its files are deleted,
- the devices that installed it stop showing it at their next refresh.

The package id stays with the author, who can upload a newer version later.

The same is available in two other places:

- In the app: *Account*, *My uploads*, *Withdraw for good…* on a row.
- In the terminal: `reiwand-ctl server withdraw ID` shows what is lost and asks (`--yes` for
  scripts).

## Moderator actions

*Withdraw from the catalog* is the hiding described below, with a reason the author sees, and
*Return to the catalog*.

*Withdraw from the repository* comes with a statement the author sees in *Account*. Every
published version is revoked and its files are kept for a counter-notice, as with the same
decision on a case in *Moderation*. Its page on the web then says *This wallpaper was taken out
of the catalog* with the day, instead of the page of an unknown address.

*Withdrawn* in *Review* lists every withdrawn wallpaper: the hidden ones and the ones withdrawn
from a case, newest first, each with who uploaded it, when and the reason. *Return to the
catalog…* on a row asks first; once confirmed the wallpaper is in the catalog again.

## Deleting as an administrator

Administrators also see *Delete this wallpaper*. It asks first, then revokes every version,
deletes its files and its votes, and keeps the id with its owner.

## Hiding a package

Moderators can hide a package without withdrawing it, with a reason that its author sees.

- It disappears from the catalog and the search.
- Whoever has it installed keeps it and receives its updates.

On the web it is *Withdraw a wallpaper by its identifier* under *More* in *Review*, with the
repository when the server has more than one. An identifier the repository does not have is named
under its field with what to do (copy it from the page of the wallpaper, under *Details*); one that
is already withdrawn says so; a reason under 10 characters is refused under its field. What you
typed stays. Once done, the page opens on *Withdrawn* with a *Done* notice.

It is also done with the API, or in the terminal with a personal token with the `mod` permission
in `REIWAND_SERVER_TOKEN`:

```sh
reiwand-ctl moderate --server https://wallpapers.example.org hide org.example.wallpaper --repo main --reason "…"
```

| Subcommand | What it does |
|------------|--------------|
| `hide` | Hides the package |
| `unhide` | Shows it again |
| `hidden` | Lists the hidden packages |

## Blocking a file

*More* in *Review* has *Block a file*: the SHA-256 of a `.wpak` file and a reason. That same file
cannot be uploaded again, even renamed. After blocking, the page opens on *Blocked files* with the
new one on top and lit, under a *Done* notice. A hash that is not 64 letters and digits is refused
under its field.

## Deleting a repository

*Repositories* has *Delete this repository…* under each repository. It asks first and says what is
lost:

- the address stops answering,
- its packages, votes, members, keys and signed index are deleted.

Devices that added it keep what they had installed and get nothing new from it. A repository
created later with the same name has other keys, so those devices refuse it instead of taking it
for the old one.

Backups made before, and mirrors you set up yourself, keep their own copy.

> **Note:** To take a package away from devices, withdraw it before deleting its repository.
