use crate::backend::qobject::Backend;
use crate::tr::tr;
use cxx_qt_lib::QString;

pub const LOG: &str = "journalctl --user -e";

fn known(name: &str) -> Option<String> {
    Some(match name.rsplit('.').next().unwrap_or_default() {
        "NotFound" => tr("It is no longer there. Refresh the list and try again."),
        "Exists" => tr("Something with that name is already there. Choose another name."),
        "Offline" => tr("There is no network connection. Connect and try again."),
        "SignedOut" => tr("The account is signed out. Sign in again in Account and try again."),
        "AccountNeeded" => tr("This needs an account. Add one in Account and try again."),
        "NeedsSecret" => tr("This needs its password or key. Enter it and try again."),
        "KeyringUnavailable" => {
            tr("The system keyring is locked or missing. Unlock or install it and try again.")
        }
        "Stale" | "Conflict" => tr("It changed in the meantime. Look at it again and repeat."),
        "Newer" => tr("This needs a newer Reiwand. Update it and try again."),
        "FlashingDisabled" => {
            tr("Wallpapers that flash are not allowed. Allow them in Settings to use this one.")
        }
        "Untrusted" | "CertificateUnknown" | "CertificateChanged" | "SignatureChanged" => {
            tr("The repository could not be verified, so nothing changed. Check its address and fingerprint.")
        }
        "NotARepository" => tr("There is no repository at that address. Check it and try again."),
        "NoAnswer" | "NoReply" | "ServiceUnknown" | "NameHasNoOwner" | "Timeout" => {
            tr("The wallpaper service does not answer. It starts again by itself within a minute.")
        }
        _ => return None,
    })
}

pub fn generic() -> String {
    tr("That did not work. The details are in the system log (%1).").replace("%1", LOG)
}

pub fn shown(name: &str) -> String {
    known(name).unwrap_or_else(generic)
}

pub fn said(name: &str, message: &str) -> String {
    eprintln!("reiwand-app: {}: {message}", if name.is_empty() { "error" } else { name });
    shown(name)
}

impl Backend {
    pub fn tr(&self, text: &QString) -> QString {
        QString::from(&tr(&text.to_string()))
    }

    pub fn said(&self, name: &QString, message: &QString) -> QString {
        QString::from(&said(&name.to_string(), &message.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::{LOG, shown};

    #[test]
    fn a_known_error_says_what_happened_and_what_to_do() {
        let said = shown("io.github.reiwand.Error.Offline");
        assert_eq!(said, "There is no network connection. Connect and try again.");
    }

    #[test]
    fn any_other_error_hides_its_text_and_points_at_the_log() {
        let said = shown("org.freedesktop.DBus.Error.Failed");
        assert!(said.contains(LOG) && !said.contains("Failed"), "{said}");
        assert_eq!(shown(""), said);
    }
}
