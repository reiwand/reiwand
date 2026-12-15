use crate::daemon::Daemon;
use crate::error::{Result, invalid};
use crate::items::limited;
use reiwand_core::Fit;
use reiwand_format::Display;
use std::path::Path;

impl Daemon {
    pub(crate) fn own_fit(&self, output: &str, shown: &Path) -> Option<Fit> {
        let uid = self.state().items.get(shown).cloned();
        let fit = uid.and_then(|uid| self.store.read(|lib| lib.fit(&uid)).ok().flatten());
        let fit = fit.and_then(|fit| fit.parse().ok());
        let mut st = self.state();
        match fit {
            Some(fit) => st.fits.insert(output.to_owned(), fit),
            None => st.fits.remove(output),
        };
        fit
    }

    pub(crate) fn scene_fit(&self, output: &str, chosen: Option<Fit>, display: &Display, canvas: Fit) -> Fit {
        let own = self.state().fits.get(output).copied();
        own.or(chosen).or(crate::look::author(display).0).unwrap_or(canvas)
    }

    pub(crate) fn shown_look(
        &self,
        (output, shown): (&str, &Path),
        (fit, background): crate::look::Look,
        display: &reiwand_format::Display,
    ) -> (Fit, [u8; 3]) {
        crate::look::look((self.own_fit(output, shown).or(fit), background), || crate::look::author(display))
    }

    pub fn set_item_fit(&self, uids: &[String], fit: &str) -> Result<()> {
        let fit = match fit.trim() {
            "none" => None,
            word => Some(word.parse::<Fit>().map_err(|e| invalid(e.to_string()))?.to_string()),
        };
        self.edit_items(uids, |lib, uids| lib.set_fit_many(uids, fit.as_deref()))?;
        self.configure_all();
        self.changes.changed("library", uids.to_vec());
        self.changes.changed("state", Vec::new());
        Ok(())
    }

    pub fn retag_items(&self, uids: &[String], add: &[String], remove: &[String]) -> Result<()> {
        limited(add, crate::items::MAX_UIDS).and(limited(remove, crate::items::MAX_UIDS))?;
        self.edit_items(uids, |lib, uids| lib.retag(uids, &strs(add), &strs(remove)))?;
        self.changes.changed("library", Vec::new());
        Ok(())
    }
}

fn strs(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}
