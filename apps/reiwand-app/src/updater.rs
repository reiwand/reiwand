use crate::backend::qobject::Backend;

impl Backend {
    pub fn self_updating(&self) -> bool {
        let exe = std::env::current_exe().ok();
        exe.as_deref().and_then(|e| e.parent()?.parent()).is_some_and(|root| root.join("update.sh").is_file())
    }
}
