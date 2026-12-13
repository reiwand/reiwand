pub(crate) const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Model,
    Inpaint,
    Runtime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asset {
    pub id: &'static str,
    pub title: &'static str,
    pub kind: Part,
    pub urls: &'static [&'static str],
    pub bytes: u64,
    pub sha256: &'static str,
    pub license: &'static str,
    pub license_url: &'static str,
    pub license_text: &'static str,
    pub file: &'static str,
    pub member: &'static str,
    pub notices: &'static str,
    pub file_sha256: &'static str,
}

pub const MODEL: Asset = Asset {
    id: "depth-anything-v2-small",
    title: "Depth Anything V2 Small",
    kind: Part::Model,
    urls: &[
        "https://github.com/fabio-sim/Depth-Anything-ONNX/releases/download/v2.0.0/depth_anything_v2_vits_dynamic.onnx",
    ],
    bytes: 99_092_268,
    sha256: "46c4e8eeda3a27f34701831b6a2ec7753d7b38779b215acb5633424703deed8f",
    license: "Apache-2.0",
    license_url: "https://github.com/DepthAnything/Depth-Anything-V2/blob/main/LICENSE",
    license_text: include_str!("../licenses/depth-anything-v2.txt"),
    file: "depth_anything_v2_vits_dynamic.onnx",
    member: "",
    notices: "",
    file_sha256: "46c4e8eeda3a27f34701831b6a2ec7753d7b38779b215acb5633424703deed8f",
};

pub const LAMA: Asset = Asset {
    id: "lama-big-fp32",
    title: "LaMa big-lama (ONNX, 512 px)",
    kind: Part::Inpaint,
    urls: &[
        "https://huggingface.co/Carve/LaMa-ONNX/resolve/c3c0c9e468934d62e79c329e35d82dd09ff8c444/lama_fp32.onnx",
        "https://huggingface.co/Carve/LaMa-ONNX/resolve/main/lama_fp32.onnx",
    ],
    bytes: 208_044_816,
    sha256: "1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6",
    license: "Apache-2.0",
    license_url: "https://github.com/advimman/lama/blob/main/LICENSE",
    license_text: include_str!("../licenses/lama.txt"),
    file: "lama_fp32.onnx",
    member: "",
    notices: "",
    file_sha256: "1faef5301d78db7dda502fe59966957ec4b79dd64e16f03ed96913c7a4eb68d6",
};

#[cfg(any(
    target_os = "android",
    all(target_os = "linux", target_env = "gnu", any(target_arch = "x86_64", target_arch = "aarch64"))
))]
const ORT: Asset = Asset {
    id: "onnxruntime",
    title: "ONNX Runtime 1.31.0",
    kind: Part::Runtime,
    urls: &[],
    bytes: 0,
    sha256: "",
    license: "MIT",
    license_url: "https://opensource.org/licenses/MIT",
    license_text: include_str!("../licenses/onnxruntime.txt"),
    file: "libonnxruntime.so.1.31.0",
    member: "",
    notices: "",
    file_sha256: "",
};

#[cfg(all(target_os = "linux", target_env = "gnu", target_arch = "x86_64"))]
pub const RUNTIME: Option<Asset> = Some(Asset {
    urls: &[
        "https://repo1.maven.org/maven2/com/microsoft/onnxruntime/onnxruntime/1.31.0/onnxruntime-1.31.0.jar",
    ],
    bytes: 50_942_147,
    sha256: "d3f903af31fe8f01300adb6b2b67297aa5bee7895909afc32e76ef29a3921149",
    member: "ai/onnxruntime/native/linux-x64/libonnxruntime.so",
    notices: "ThirdPartyNotices.txt",
    file_sha256: "b92844ae8e1df7e8e14f63c1d3731e3cd2175bd445dd0c1a1fe5aeff44e044c0",
    ..ORT
});

#[cfg(all(target_os = "linux", target_env = "gnu", target_arch = "aarch64"))]
pub const RUNTIME: Option<Asset> = Some(Asset {
    urls: &[
        "https://repo1.maven.org/maven2/com/microsoft/onnxruntime/onnxruntime/1.31.0/onnxruntime-1.31.0.jar",
    ],
    bytes: 50_942_147,
    sha256: "d3f903af31fe8f01300adb6b2b67297aa5bee7895909afc32e76ef29a3921149",
    member: "ai/onnxruntime/native/linux-aarch64/libonnxruntime.so",
    notices: "ThirdPartyNotices.txt",
    file_sha256: "d343c1a1ab222b755d1b647f0d7cf9b673b839ec3e44cc1337d0725042e13fdd",
    ..ORT
});

#[cfg(target_os = "android")]
const AAR: Asset = Asset {
    urls: &[
        "https://repo1.maven.org/maven2/com/microsoft/onnxruntime/onnxruntime-android/1.31.0/onnxruntime-android-1.31.0.aar",
    ],
    bytes: 55_138_854,
    sha256: "72683787a80d0608a3121b967d8e1239aef48286826661c953211626690540a7",
    file: "libonnxruntime.so",
    ..ORT
};

#[cfg(all(target_os = "android", target_arch = "aarch64"))]
pub const RUNTIME: Option<Asset> = Some(Asset {
    member: "jni/arm64-v8a/libonnxruntime.so",
    file_sha256: "8005a741e57117b4d7b476417706c0e9af13cf1b89db47e60f0cbc56e1af91e0",
    ..AAR
});

#[cfg(all(target_os = "android", target_arch = "x86_64"))]
pub const RUNTIME: Option<Asset> = Some(Asset {
    member: "jni/x86_64/libonnxruntime.so",
    file_sha256: "068896846a7fe679cf780c1c532745286d9ef2e469f3dbde5bb9cf2c02095b18",
    ..AAR
});

#[cfg(not(any(
    all(target_os = "android", any(target_arch = "x86_64", target_arch = "aarch64")),
    all(target_os = "linux", target_env = "gnu", any(target_arch = "x86_64", target_arch = "aarch64"))
)))]
pub const RUNTIME: Option<Asset> = None;

impl Asset {
    pub fn hosts(&self) -> String {
        let mut seen = std::collections::BTreeSet::new();
        let hosts = self.urls.iter().filter_map(|u| u.split('/').nth(2)).filter(|h| seen.insert(*h));
        hosts.collect::<Vec<_>>().join(", ")
    }

    pub fn archive(&self) -> &'static str {
        self.urls.first().and_then(|u| u.rsplit('/').next()).unwrap_or(self.file)
    }

    pub fn notice(&self) -> String {
        let (title, license, url, sha) = (self.title, self.license, self.license_url, self.sha256);
        let sources = self.urls.join("\n        ");
        let third =
            if self.notices.is_empty() { String::new() } else { format!("Third-party notices: {NOTICES}\n") };
        format!(
            "{title}\nLicense: {license} ({url}), full text in LICENSE.txt\n{third}Source: {sources}\nSHA-256: {sha}\n"
        )
    }
}

pub fn assets() -> Vec<Asset> {
    [MODEL, LAMA].into_iter().chain(RUNTIME).collect()
}

pub fn find(id: &str) -> Option<Asset> {
    assets().into_iter().find(|a| a.id == id)
}
