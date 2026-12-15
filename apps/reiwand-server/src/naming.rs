//! The words a reader sees for a wallpaper: its title and description in the reader's language,
//! and its tags and facets as words instead of ids.

use crate::App;
use crate::lang::{Lang, current};
use reiwand_format::Limits;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

type Said = (String, String);

fn seen() -> &'static Mutex<HashMap<(String, &'static str), Option<Said>>> {
    static SEEN: OnceLock<Mutex<HashMap<(String, &'static str), Option<Said>>>> = OnceLock::new();
    SEEN.get_or_init(Mutex::default)
}

fn read(app: &App, item: &Value, lang: &str) -> Option<Said> {
    let (repo, id, version) = (item["repo"].as_str()?, item["id"].as_str()?, item["version"].as_str()?);
    let dir = crate::scope::resolve(app, repo).ok()?.dir.clone();
    let path = dir.join("packages").join(id).join(format!("{version}.wpak"));
    let package = reiwand_format::open(&path, &Limits::default()).ok()?;
    let m = package.manifest;
    let wanted = [lang.to_owned()];
    Some((m.title_in(&wanted), m.pick(&m.description, &wanted)))
}

/// Puts the title and description of the package in the reader's language when its manifest has
/// them; the stored ones stay when the file cannot be read.
pub fn localize(app: &App, item: &mut Value) {
    let Some(sha) = item["sha256"].as_str().map(str::to_owned) else { return };
    let lang = current().code();
    let key = (sha.clone(), lang);
    let cached = seen().lock().unwrap_or_else(PoisonError::into_inner).get(&key).cloned();
    let said = cached.unwrap_or_else(|| {
        let found = read(app, item, lang);
        seen().lock().unwrap_or_else(PoisonError::into_inner).insert(key, found.clone());
        found
    });
    if let Some((title, description)) = said.filter(|(title, _)| !title.is_empty()) {
        item["title"] = Value::String(title);
        item["description"] = Value::String(description);
    }
}

const TAGS: [(&str, &str, &str); 85] = [
    ("3d", "3D", "3D"),
    ("abstract", "Abstract", "Abstracto"),
    ("animals", "Animals", "Animales"),
    ("anime", "Anime", "Anime"),
    ("architecture", "Architecture", "Arquitectura"),
    ("art", "Art", "Arte"),
    ("audio", "Audio", "Audio"),
    ("autumn", "Autumn", "Otoño"),
    ("beach", "Beach", "Playa"),
    ("black", "Black", "Negro"),
    ("blue", "Blue", "Azul"),
    ("car", "Car", "Coche"),
    ("cars", "Cars", "Coches"),
    ("cat", "Cat", "Gato"),
    ("city", "City", "Ciudad"),
    ("clouds", "Clouds", "Nubes"),
    ("colorful", "Colorful", "Colorido"),
    ("cyberpunk", "Cyberpunk", "Ciberpunk"),
    ("dark", "Dark", "Oscuro"),
    ("depth", "Depth", "Profundidad"),
    ("desert", "Desert", "Desierto"),
    ("dog", "Dog", "Perro"),
    ("dragon", "Dragon", "Dragón"),
    ("dream", "Dream", "Sueño"),
    ("example", "Example", "Ejemplo"),
    ("fantasy", "Fantasy", "Fantasía"),
    ("fire", "Fire", "Fuego"),
    ("flowers", "Flowers", "Flores"),
    ("forest", "Forest", "Bosque"),
    ("galaxy", "Galaxy", "Galaxia"),
    ("game", "Game", "Juego"),
    ("games", "Games", "Juegos"),
    ("geometric", "Geometric", "Geométrico"),
    ("gradient", "Gradient", "Degradado"),
    ("green", "Green", "Verde"),
    ("lake", "Lake", "Lago"),
    ("landscape", "Landscape", "Paisaje"),
    ("light", "Light", "Luz"),
    ("lofi", "Lo-fi", "Lo-fi"),
    ("media", "Media", "Multimedia"),
    ("minimal", "Minimal", "Minimalista"),
    ("minimalism", "Minimalism", "Minimalismo"),
    ("minimalist", "Minimalist", "Minimalista"),
    ("moon", "Moon", "Luna"),
    ("mountain", "Mountain", "Montaña"),
    ("mountains", "Mountains", "Montañas"),
    ("music", "Music", "Música"),
    ("nature", "Nature", "Naturaleza"),
    ("neon", "Neon", "Neón"),
    ("night", "Night", "Noche"),
    ("ocean", "Ocean", "Océano"),
    ("orange", "Orange", "Naranja"),
    ("particles", "Particles", "Partículas"),
    ("pastel", "Pastel", "Pastel"),
    ("pink", "Pink", "Rosa"),
    ("pointer", "Pointer", "Puntero"),
    ("portrait", "Portrait", "Retrato"),
    ("purple", "Purple", "Morado"),
    ("rain", "Rain", "Lluvia"),
    ("red", "Red", "Rojo"),
    ("retro", "Retro", "Retro"),
    ("river", "River", "Río"),
    ("robot", "Robot", "Robot"),
    ("sci-fi", "Sci-fi", "Ciencia ficción"),
    ("scifi", "Sci-fi", "Ciencia ficción"),
    ("script", "Script", "Script"),
    ("sea", "Sea", "Mar"),
    ("sky", "Sky", "Cielo"),
    ("snow", "Snow", "Nieve"),
    ("sound", "Sound", "Sonido"),
    ("space", "Space", "Espacio"),
    ("stars", "Stars", "Estrellas"),
    ("summer", "Summer", "Verano"),
    ("sunrise", "Sunrise", "Amanecer"),
    ("sunset", "Sunset", "Atardecer"),
    ("technology", "Technology", "Tecnología"),
    ("texture", "Texture", "Textura"),
    ("train", "Train", "Tren"),
    ("trees", "Trees", "Árboles"),
    ("wall", "Wall", "Pared"),
    ("water", "Water", "Agua"),
    ("waves", "Waves", "Ondas"),
    ("white", "White", "Blanco"),
    ("winter", "Winter", "Invierno"),
    ("yellow", "Yellow", "Amarillo"),
];

const FACETS: [(&str, &str, &str); 29] = [
    ("1080p", "Full HD", "Full HD"),
    ("1440p", "QHD", "QHD"),
    ("4k", "4K", "4K"),
    ("5k", "5K", "5K"),
    ("720p", "HD", "HD"),
    ("8k", "8K", "8K"),
    ("android", "Runs on phones", "Funciona en el teléfono"),
    ("animated", "Moves", "Con movimiento"),
    ("audio", "Follows the music", "Sigue la música"),
    ("clicks", "Answers clicks", "Responde a los clics"),
    ("clock", "Shows the time", "Muestra la hora"),
    ("compute", "Needs a capable graphics card", "Necesita una tarjeta gráfica capaz"),
    ("customizable", "Customizable", "Personalizable"),
    ("desktop", "Runs on the desktop", "Funciona en el escritorio"),
    ("hdr", "HDR", "HDR"),
    ("landscape", "Landscape", "Horizontal"),
    ("localized", "In several languages", "En varios idiomas"),
    ("mature", "Mature", "Maduro"),
    ("media", "Shows what is playing", "Muestra lo que suena"),
    ("network", "Uses the network", "Usa la red"),
    ("photosensitive", "Flashing lights", "Luces intermitentes"),
    ("pointer", "Follows the pointer", "Sigue al puntero"),
    ("portrait", "Portrait", "Vertical"),
    ("scripts", "Runs scripts", "Ejecuta scripts"),
    ("sound", "Plays sound", "Tiene sonido"),
    ("square", "Square", "Cuadrado"),
    ("storage", "Keeps its own data", "Guarda sus propios datos"),
    ("ultrawide", "Ultrawide", "Ultrapanorámico"),
    ("rgb", "Lights RGB devices", "Enciende luces RGB"),
];

fn said(table: &[(&str, &str, &str)], id: &str) -> String {
    match table.iter().find(|(key, ..)| *key == id) {
        Some((_, en, es)) => (if current() == Lang::Es { es } else { en }).to_string(),
        None => id.to_owned(),
    }
}

fn listed(table: &[(&str, &str, &str)], value: &Value) -> String {
    let ids = value.as_array().into_iter().flatten().filter_map(Value::as_str);
    ids.map(|id| said(table, id)).collect::<Vec<_>>().join(", ")
}

/// The tags of a package as words; a tag Reiwand has no word for stays as the author wrote it.
pub fn tags(value: &Value) -> String {
    listed(&TAGS, value)
}

/// The facets of a package as words.
pub fn facets(value: &Value) -> String {
    listed(&FACETS, value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::within;
    use serde_json::json;

    #[test]
    fn tags_and_facets_read_as_words() {
        let (tags, facets) =
            (json!(["example", "landscape", "my-own"]), json!(["1080p", "pointer", "desktop"]));
        let es = within(Lang::Es, || (super::tags(&tags), super::facets(&facets)));
        assert_eq!(es.0, "Ejemplo, Paisaje, my-own");
        assert_eq!(es.1, "Full HD, Sigue al puntero, Funciona en el escritorio");
        let en = within(Lang::En, || super::tags(&tags));
        assert_eq!(en, "Example, Landscape, my-own");
        let keys: std::collections::HashSet<_> = TAGS.iter().map(|t| t.0).collect();
        assert_eq!(keys.len(), TAGS.len(), "a tag twice");
    }
}
