use image::RgbaImage;
use std::sync::{Arc, Mutex, PoisonError};

type Reload = Box<dyn Fn() -> Option<Arc<RgbaImage>> + Send + Sync>;
type Relevel = Box<dyn Fn() -> Option<Vec<RgbaImage>> + Send + Sync>;

pub struct Pixels {
    size: (u32, u32),
    kept: Mutex<Option<Arc<RgbaImage>>>,
    reload: Option<Reload>,
    packed: Option<Arc<Vec<u8>>>,
    levels: Mutex<Vec<Arc<RgbaImage>>>,
    own: usize,
    relevel: Option<Relevel>,
    late: bool,
}

fn held<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

fn fresh(reload: impl Fn() -> Option<RgbaImage> + Send + Sync + 'static) -> Option<Reload> {
    Some(Box::new(move || reload().map(Arc::new)))
}

impl Pixels {
    fn made(size: (u32, u32), kept: Option<Arc<RgbaImage>>, reload: Option<Reload>) -> Pixels {
        let (kept, levels) = (Mutex::new(kept), Mutex::new(Vec::new()));
        Pixels { size, kept, reload, packed: None, levels, own: 0, relevel: None, late: false }
    }

    pub fn new(image: impl Into<Arc<RgbaImage>>) -> Arc<Pixels> {
        let image = image.into();
        Arc::new(Pixels::made(image.dimensions(), Some(image), None))
    }

    pub fn leveled(image: impl Into<Arc<RgbaImage>>, levels: Vec<RgbaImage>) -> Arc<Pixels> {
        let image = image.into();
        let levels: Vec<_> = levels.into_iter().map(Arc::new).collect();
        let own = levels.len();
        let made = Pixels::made(image.dimensions(), Some(image), None);
        Arc::new(Pixels { levels: Mutex::new(levels), own, ..made })
    }

    pub fn over(
        base: Arc<Pixels>,
        own: usize,
        relevel: impl Fn() -> Option<Vec<RgbaImage>> + Send + Sync + 'static,
    ) -> Arc<Pixels> {
        let size = base.size;
        let reload: Reload = Box::new(move || {
            let image = base.image();
            base.release();
            image
        });
        let made = Pixels::made(size, None, Some(reload));
        Arc::new(Pixels { own, relevel: Some(Box::new(relevel)), late: true, ..made })
    }

    pub fn levels(&self) -> Vec<Arc<RgbaImage>> {
        let mut levels = held(&self.levels);
        if levels.len() != self.own {
            let read = self.relevel.as_ref().and_then(|relevel| relevel());
            *levels = read.unwrap_or_default().into_iter().map(Arc::new).collect();
        }
        levels.clone()
    }

    pub fn own(&self) -> usize {
        self.own
    }

    pub fn ktx2(bytes: Vec<u8>) -> Result<Arc<Pixels>, reiwand_ktx2::Error> {
        let info = reiwand_ktx2::info(&bytes)?;
        let packed = Arc::new(bytes);
        let held = packed.clone();
        let reload = fresh(move || reiwand_ktx2::rgba(&held, reiwand_ktx2::MAX_SIDE).ok());
        Ok(Arc::new(Pixels { packed: Some(packed), ..Pixels::made(info.picture(0), None, reload) }))
    }

    pub fn packed(&self) -> Option<&Arc<Vec<u8>>> {
        self.packed.as_ref()
    }

    pub fn reloadable(
        image: impl Into<Arc<RgbaImage>>,
        reload: impl Fn() -> Option<RgbaImage> + Send + Sync + 'static,
    ) -> Arc<Pixels> {
        let image = image.into();
        Arc::new(Pixels::made(image.dimensions(), Some(image), fresh(reload)))
    }

    pub fn deferred(
        size: (u32, u32),
        reload: impl Fn() -> Option<RgbaImage> + Send + Sync + 'static,
    ) -> Arc<Pixels> {
        Arc::new(Pixels { late: true, ..Pixels::made(size, None, fresh(reload)) })
    }

    pub fn reread(&self, reload: impl Fn() -> Option<RgbaImage> + Send + Sync + 'static) -> Arc<Pixels> {
        Arc::new(Pixels {
            late: self.late,
            ..Pixels::made(self.size, held(&self.kept).clone(), fresh(reload))
        })
    }

    pub fn releveled(
        &self,
        reload: impl Fn() -> Option<RgbaImage> + Send + Sync + 'static,
        relevel: impl Fn() -> Option<Vec<RgbaImage>> + Send + Sync + 'static,
    ) -> Arc<Pixels> {
        let made = Pixels::made(self.size, held(&self.kept).clone(), fresh(reload));
        let (levels, relevel): (_, Relevel) = (Mutex::new(held(&self.levels).clone()), Box::new(relevel));
        Arc::new(Pixels { levels, own: self.own, relevel: Some(relevel), late: self.late, ..made })
    }

    pub fn late(&self) -> bool {
        self.late
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    pub fn bytes(&self) -> u64 {
        let (w, h) = (u64::from(self.size.0), u64::from(self.size.1));
        let level = |k: u32| (w >> k).max(1).saturating_mul((h >> k).max(1)).saturating_mul(4);
        (0..=self.own.min(31) as u32).map(level).fold(0, u64::saturating_add)
    }

    pub fn stays(&self) -> bool {
        self.reload.is_none() && self.resident()
    }

    pub fn resident(&self) -> bool {
        held(&self.kept).is_some()
    }

    pub fn image(&self) -> Option<Arc<RgbaImage>> {
        let mut kept = held(&self.kept);
        if kept.is_none() {
            *kept = self.reload.as_ref()?().filter(|i| i.dimensions() == self.size);
        }
        kept.clone()
    }

    pub(crate) fn release(&self) {
        if self.reload.is_some() {
            *held(&self.kept) = None;
        }
        if self.relevel.is_some() {
            held(&self.levels).clear();
        }
    }
}

impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixels({}x{}, resident {})", self.size.0, self.size.1, self.resident())
    }
}
