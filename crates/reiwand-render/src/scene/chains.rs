use super::pipes::{Key, Mode, Pipes, Shader, module};
use crate::Renderer;
use reiwand_scene::{
    CHAIN_ENTRY, Descriptor, Output, Quality, Scene, descriptor, effect_source, fused_at, fusion,
    straightened,
};
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use wgpu::{ShaderModule, TextureFormat};

#[derive(Default)]
pub(crate) struct Shelf {
    pub(crate) modules: HashMap<u64, ShaderModule>,
    pub(crate) cache: HashMap<Key, wgpu::RenderPipeline>,
    pub(crate) owned: HashMap<u64, Arc<Descriptor>>,
    pub(crate) held: HashMap<u64, usize>,
}

pub(crate) struct Lease(Vec<u64>, Arc<Mutex<Shelf>>);

pub(crate) fn lock(shelf: &Mutex<Shelf>) -> MutexGuard<'_, Shelf> {
    shelf.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn put<K: Eq + std::hash::Hash, V>(map: &mut HashMap<K, V>, key: K, value: V) -> Option<V> {
    match map.entry(key) {
        Entry::Occupied(_) => Some(value),
        Entry::Vacant(free) => {
            free.insert(value);
            None
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        let (mut modules, mut pipelines) = (Vec::new(), Vec::new());
        let mut shelf = lock(&self.1);
        for key in &self.0 {
            let Some(n) = shelf.held.get_mut(key) else { continue };
            *n -= 1;
            if *n == 0 {
                shelf.held.remove(key);
                modules.extend(shelf.modules.remove(key));
                shelf.owned.remove(key);
                let own =
                    |(shader, ..): &Key| matches!(shader, Shader::Fx(k, _) | Shader::Own(k, ..) if k == key);
                pipelines.extend(shelf.cache.extract_if(|k, _| own(k)).map(|(_, p)| p));
            }
        }
        drop(shelf);
        drop((modules, pipelines));
    }
}

impl Pipes {
    pub(crate) fn chain<'d>(
        &self,
        device: &wgpu::Device,
        chain: impl Iterator<Item = &'d Descriptor> + Clone,
        lease: Option<&mut Lease>,
    ) -> u64 {
        let key = digest(chain.clone().map(|d| d.id.as_str()));
        let mut shelf = lock(&self.shelf);
        if let Some(lease) = lease.filter(|l| !l.0.contains(&key)) {
            *shelf.held.entry(key).or_default() += 1;
            lease.0.push(key);
        }
        let have = shelf.modules.contains_key(&key);
        drop(shelf);
        if !have {
            super::pipes::compiled(1);
            let made = module(device, straightened(effect_source(&chain.collect::<Vec<_>>())));
            let spare = put(&mut lock(&self.shelf).modules, key, made);
            drop(spare);
        }
        key
    }

    pub(crate) fn hold(&self, key: u64, lease: &mut Lease) {
        let mut shelf = lock(&self.shelf);
        if !lease.0.contains(&key) {
            *shelf.held.entry(key).or_default() += 1;
            lease.0.push(key);
        }
    }

    pub(crate) fn prepare(
        &self,
        device: &wgpu::Device,
        scene: &Scene,
        format: TextureFormat,
        state: TextureFormat,
    ) -> Lease {
        let mut lease = Lease(Vec::new(), self.shelf.clone());
        let base = self.chain(device, std::iter::empty::<&Descriptor>(), Some(&mut lease));
        let _ = self.get(device, Shader::Fx(base, "fs_mask_mix"), Mode::Replace, format);
        let glow = scene.canvas.bloom.as_ref().and_then(|_| descriptor("bloom"));
        let used = scene.drawable().flat_map(|l| l.effects.iter().filter_map(|e| descriptor(&e.effect)));
        for d in used.chain(glow).flat_map(|d| std::iter::once(d).chain(d.lite.as_deref())) {
            let key = self.chain(device, std::iter::once(d), Some(&mut lease));
            for pass in &d.passes {
                let target = if pass.output == Output::Next { format } else { state };
                let _ = self.get(device, Shader::Fx(key, &pass.entry), Mode::Replace, target);
            }
        }
        for layer in scene.drawable() {
            for run in fusion(&layer.effects) {
                let chain = layer.effects[run].iter().filter_map(|e| descriptor(&e.effect));
                let key = self.chain(device, chain, Some(&mut lease));
                let _ = self.get(device, Shader::Fx(key, CHAIN_ENTRY), Mode::Replace, format);
            }
            for q in [Quality::Q0, Quality::Q1, Quality::Q2] {
                for chain in fused_at(scene, &layer.effects, q) {
                    let key = self.chain(device, chain.into_iter(), Some(&mut lease));
                    let _ = self.get(device, Shader::Fx(key, CHAIN_ENTRY), Mode::Replace, format);
                }
            }
        }
        lease
    }
}

fn digest<'a>(ids: impl Iterator<Item = &'a str>) -> u64 {
    let mut h = DefaultHasher::new();
    ids.for_each(|id| id.hash(&mut h));
    h.finish()
}

impl Renderer {
    pub fn effect_shader(&self, chain: &[&str]) -> bool {
        lock(&self.pipes().shelf).modules.contains_key(&digest(chain.iter().copied()))
    }
}
