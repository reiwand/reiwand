use crate::{init, make};
use gstreamer as gst;
use gstreamer::prelude::*;

pub(crate) fn preload_hardware() {
    let registry = gst::Registry::get();
    let hardware = |feature: &gst::PluginFeature| {
        feature.downcast_ref::<gst::ElementFactory>().is_some_and(|f| f.klass().contains("Hardware"))
    };
    for feature in registry.features_filtered(hardware, false) {
        if let Err(e) = feature.plugin().map_or(Ok(()), |plugin| plugin.load().map(drop)) {
            tracing::debug!("hardware codec plug-in did not load: {e}");
        }
    }
}

#[doc(hidden)]
pub fn create_first_elements() -> usize {
    let made = ["playbin", "decodebin", "matroskademux", "qtdemux", "videoconvert"]
        .map(|f| init().ok().and_then(|()| make(f).ok()));
    made.iter().flatten().count()
}

pub(crate) fn local_sources_only() {
    let registry = gst::Registry::get();
    let remote = |feature: &gst::PluginFeature| {
        feature.downcast_ref::<gst::ElementFactory>().is_some_and(|f| {
            let fetches = f.uri_type() == gst::URIType::Src
                && f.uri_protocols().iter().any(|p| !["file", "appsrc"].contains(&p.as_str()));
            fetches || ["Network", "Adaptive"].iter().any(|k| f.klass().contains(k))
        })
    };
    registry.features_filtered(remote, false).iter().for_each(|f| registry.remove_feature(f));
}
