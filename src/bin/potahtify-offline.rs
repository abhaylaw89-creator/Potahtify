#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::{cell::RefCell, rc::Rc, fs, path::{Path, PathBuf}};
use std::{collections::{HashMap, HashSet}, time::{Duration, SystemTime, UNIX_EPOCH}};
use rodio::Source;
use slint::{SharedString, VecModel};
use discord_rich_presence::{
    activity, DiscordIpc, DiscordIpcClient
};

slint::slint! {
    import { Slider, LineEdit, ListView, AboutSlint } from "std-widgets.slint";

    export struct TrackRow {
        index: int,
        name: string,
        artist: string,
        favourite: bool,
    }

    
component AuroraButton inherits Rectangle {
    in property <string> text;
    in property <bool> enabled: true;
    in property <string> accessibility-label: root.text;
    in property <bool> primary:
        root.text == "Play" || root.text == "Pause";

    callback clicked();

    min-height: 34px;
    preferred-height: 38px;
    min-width: label.preferred-width + 24px;
    border-radius: 10px;
    border-width: 1px;

    border-color: kb.has-focus ? #c4b5fd : #554964;

    background: !root.enabled ? #38323f :
        root.primary ?
            (touch.has-hover ? #d9caff : #c4b5fd) :
            (touch.pressed ? #665478 :
                touch.has-hover ? #51435f : rgb(64, 54, 78));

    accessible-role: button;
    accessible-label: root.accessibility-label;
    accessible-enabled: root.enabled;

    accessible-action-default => {
        if (root.enabled) {
            root.clicked();
        }
    }

    label := Text {
        text: root.text;
        color: root.primary ? #211d29 : #e4d9fa;
        font-size: 14px;
        font-weight: 600;
        horizontal-alignment: center;
        vertical-alignment: center;
    }

    kb := FocusScope {
        enabled: root.enabled;

        key-released(event) => {
            if (event.text == Key.Space || event.text == Key.Return) {
                root.clicked();
                return accept;
            }
            return reject;
        }

        touch := TouchArea {
            enabled: root.enabled;
            mouse-cursor: pointer;

            clicked => {
                kb.focus();
                root.clicked();
            }
        }
    }

    animate background {
        duration: 120ms;
    }
}

export component MainWindow inherits Window {
        title: "Potahtify - Offline Edition";
    icon: @image-url("../../assets/potahtify.png");
        width: 1000px;
        height: 620px;
        background: #211d29;

        in property <[TrackRow]> tracks;
        in property <int> selected: -1;
        in property <string> artist: "";
        in property <image> cover;
        in property <bool> has-cover: false;
        in property <string> song: "No song selected";
        in property <string> status: "Import your music to get started";
        in property <bool> playing: false;
        in property <float> position: 0;
        in property <float> total: 0;
        in property <string> elapsed: "0:00";
        in property <string> duration: "0:00";

        in-out property <bool> editing: false;
        in-out property <int> edit-index: -1;
        in-out property <string> draft-title;
        in-out property <string> draft-artist;

        in property <bool> favourites-only: false;
        in property <bool> is-favourite: false;
        in property <bool> shuffle-enabled: false;
        in property <int> repeat-mode: 0;

        callback switch-library(bool);
        callback toggle-favourite();
        callback toggle-shuffle();
        callback cycle-repeat();
        callback save-song-info(int, string, string);
        callback restore-song-info(int);
        callback import-files();
        callback import-folder();
        callback filter(string);
        callback play-track(int);
        callback toggle-play();
        callback previous();
        callback next();
        callback seek(float);
        callback change-volume(float);

        about-popup := PopupWindow {
            x: 28px;
            y: 80px;
            width: 320px;
            height: 200px;
            Rectangle {
                background: #302a3b;
                border-radius: 12px;
                VerticalLayout {
                    padding: 16px;
                    spacing: 10px;
                    Text {
                        text: "Potahtify 0.6.1";
                        color: #c4b5fd;
                        font-size: 20px;
                        font-weight: 700;
                    }
                    Text {
                        text: "Offline Edition";
                        color: #d8a5be;
                    }
                    AboutSlint {}
                    AuroraButton {
                        text: "Close";
                        clicked => { about-popup.close(); }
                    }
                }
            }
        }

        VerticalLayout {
            padding: 12px;
            spacing: 12px;

            HorizontalLayout {
                spacing: 12px;

                Rectangle {
                    width: 175px;
                    background: #302a3b;
                    border-radius: 14px;

                    VerticalLayout {
                        padding: 16px;
                        spacing: 14px;

                        Text {
                            text: "Potahtify";
                            color: #c4b5fd;
                            font-size: 25px;
                            font-weight: 700;
                        }

                        Text {
                            text: "YOUR LIBRARY";
                            color: #8dc9bd;
                            font-size: 12px;
                        }

                        AuroraButton {
                            text: "All music";
                            primary: !root.favourites-only;
                            clicked => { root.switch-library(false); }
                        }

                        AuroraButton {
                            text: "Favourites";
                            primary: root.favourites-only;
                            clicked => { root.switch-library(true); }
                        }

                        AuroraButton {
                            text: "Import Music";
                            clicked => { root.import-files(); }
                        }

                        AuroraButton {
                            text: "Import Folder";
                            clicked => { root.import-folder(); }
                        }

                        Rectangle {}

                        AuroraButton {
                            text: "About";
                            clicked => { about-popup.show(); }
                        }

                        Text {
                            text: "Offline Edition";
                            color: #d8a5be;
                            font-size: 12px;
                        }
                    }
                }

                Rectangle {
                    background: #292432;
                    border-radius: 14px;
                    horizontal-stretch: 1;

                    VerticalLayout {
                        padding: 16px;
                        spacing: 12px;

                        LineEdit {
                            placeholder-text: "Search your music...";
                            edited(value) => { root.filter(value); }
                        }

                        Rectangle {
                            height: 100px;
                            border-radius: 12px;
                            background: @linear-gradient(
                                90deg, #65547d, #416563
                            );

                            Text {
                                text: root.favourites-only ? "Your favourites" : "Your music library";
                                color: #f2edf8;
                                font-size: 26px;
                                font-weight: 700;
                                horizontal-alignment: center;
                                vertical-alignment: center;
                            }
                        }

                        Text {
                            text: root.status;
                            color: #b0a6bd;
                            font-size: 12px;
                            wrap: word-wrap;
                        }

                        ListView {
                            vertical-stretch: 1;

                            for track in root.tracks: Rectangle {
                                height: 58px;
                                border-radius: 8px;
                                background: root.selected == track.index
                                    ? #514365 : #332d40;

                                HorizontalLayout {
                                    padding: 10px;
                                    spacing: 10px;

                                    Text {
                                        text: "♫";
                                        color: #c4b5fd;
                                        font-size: 19px;
                                        vertical-alignment: center;
                                    }

                                    VerticalLayout {
                                        horizontal-stretch: 1;
                                        spacing: 3px;
                                        Text {
                                            text: track.name;
                                            color: #f2edf8;
                                            font-weight: 600;
                                            overflow: elide;
                                        }
                                        Text {
                                            text: track.artist;
                                            color: #b0a6bd;
                                            font-size: 12px;
                                            overflow: elide;
                                        }
                                    }
                                    if track.favourite: Text {
                                        text: "♥";
                                        color: #d8a5be;
                                        font-size: 19px;
                                        vertical-alignment: center;
                                    }
                                }

                                TouchArea {
                                    clicked => {
                                        root.play-track(track.index);
                                    }
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    width: 240px;
                    background: #302a3b;
                    border-radius: 14px;

                    VerticalLayout {
                        padding: 16px;
                        spacing: 14px;

                        Text {
                            text: root.editing ? "EDIT SONG INFO" : "NOW PLAYING";
                            color: #8dc9bd;
                            font-weight: 600;
                        }

                        if !root.editing: Rectangle {
                            height: 205px;
                            border-radius: 14px;
                            clip: true;
                            background: @linear-gradient(135deg, #79638d, #497470);

                            if root.has-cover: Image {
                                source: root.cover;
                                width: parent.width;
                                height: parent.height;
                                image-fit: contain;
                            }
                            if !root.has-cover: Text {
                                text: "♫";
                                color: #e4d9fa;
                                font-size: 85px;
                                horizontal-alignment: center;
                                vertical-alignment: center;
                            }
                        }

                        if !root.editing: Text {
                            text: root.song;
                            color: #f2edf8;
                            font-size: 19px;
                            font-weight: 600;
                            wrap: word-wrap;
                            max-height: 48px;
                        }

                        if !root.editing && root.artist != "": Text {
                            text: root.artist;
                            color: #b0a6bd;
                            font-size: 14px;
                            wrap: word-wrap;
                            max-height: 36px;
                        }

                        if !root.editing: Text {
                            text: root.playing ? "Playing" : "Not playing";
                            color: #a8c9b4;
                        }

                        if !root.editing: HorizontalLayout {
                            spacing: 8px;
                            AuroraButton {
                                text: "Edit song info";
                                enabled: root.selected >= 0;
                                clicked => {
                                    root.edit-index = root.selected;
                                    root.draft-title = root.song;
                                    root.draft-artist = root.artist;
                                    root.editing = true;
                                }
                            }
                            AuroraButton {
                                width: 44px;
                                text: root.is-favourite ? "♥" : "♡";
                                accessibility-label: root.is-favourite ? "Remove from favourites" : "Add to favourites";
                                primary: root.is-favourite;
                                enabled: root.selected >= 0;
                                clicked => { root.toggle-favourite(); }
                            }
                        }

                        if root.editing: VerticalLayout {
                            spacing: 12px;

                            Text { text: "Title"; color: #b0a6bd; }
                            LineEdit {
                                text <=> root.draft-title;
                                placeholder-text: "Song title";
                            }
                            Text { text: "Artist"; color: #b0a6bd; }
                            LineEdit {
                                text <=> root.draft-artist;
                                placeholder-text: "Artist name";
                            }

                            AuroraButton {
                                text: "Save changes";
                                primary: true;
                                enabled: root.draft-title != "";
                                clicked => {
                                    root.save-song-info(root.edit-index, root.draft-title, root.draft-artist);
                                }
                            }
                            AuroraButton {
                                text: "Restore file tags";
                                clicked => { root.restore-song-info(root.edit-index); }
                            }
                            AuroraButton {
                                text: "Cancel";
                                clicked => { root.editing = false; }
                            }
                            Text {
                                text: "Changes are saved in Potahtify only.";
                                color: #b0a6bd;
                                font-size: 12px;
                                wrap: word-wrap;
                            }
                        }

                        Rectangle {}
                    }
                }
            }

            Rectangle {
                height: 100px;
                background: #393145;
                border-radius: 14px;

                HorizontalLayout {
                    padding: 14px;
                    spacing: 16px;

                    Text {
                        text: root.song;
                        color: #c4b5fd;
                        width: 180px;
                        overflow: elide;
                        vertical-alignment: center;
                    }

                    VerticalLayout {
                        horizontal-stretch: 1;
                        spacing: 8px;

                        HorizontalLayout {
                            spacing: 10px;

                            AuroraButton {
                                text: root.shuffle-enabled ? "Shuffle on" : "Shuffle";
                                primary: root.shuffle-enabled;
                                accessibility-label: root.shuffle-enabled ? "Disable shuffle" : "Enable shuffle";
                                clicked => { root.toggle-shuffle(); }
                            }

                            AuroraButton {
                                text: "Previous";
                                clicked => { root.previous(); }
                            }

                            AuroraButton {
                                text: root.playing ? "Pause" : "Play";
                                clicked => { root.toggle-play(); }
                            }

                            AuroraButton {
                                text: "Next";
                                clicked => { root.next(); }
                            }

                            AuroraButton {
                                text: root.repeat-mode == 1 ? "Repeat all" :
                                    root.repeat-mode == 2 ? "Repeat one" : "Repeat off";
                                primary: root.repeat-mode != 0;
                                clicked => { root.cycle-repeat(); }
                            }
                        }

                        HorizontalLayout {
                            spacing: 8px;

                            Text {
                                text: root.elapsed;
                                color: #b0a6bd;
                            }

                            Slider {
                                minimum: 0;
                                maximum: root.total > 0 ? root.total : 1;
                                value: root.position;
                                released(v) => { root.seek(v); }
                            }

                            Text {
                                text: root.duration;
                                color: #b0a6bd;
                            }
                        }
                    }

                    VerticalLayout {
                        width: 115px;

                        Text {
                            text: "Volume";
                            color: #8dc9bd;
                        }

                        Slider {
                            minimum: 0;
                            maximum: 100;
                            value: 50;
                            changed(v) => {
                                root.change-volume(v / 100);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct SongInfo {
    title: String,
    artist: String,
}

#[derive(Default)]
struct Library {
    paths: Vec<PathBuf>,
    current: Option<usize>,
    filter: String,
    file_info: HashMap<PathBuf, SongInfo>,
    overrides: HashMap<PathBuf, SongInfo>,
    override_error: Option<String>,
    favourites: HashSet<PathBuf>,
    favourite_error: Option<String>,
    favourites_only: bool,
    shuffle: bool,
    repeat_mode: i32,
    shuffle_bag: Vec<usize>,
    shuffle_history: Vec<usize>,
    shuffle_ready: bool,
    rng: u64,
}

fn library_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|p| {
            PathBuf::from(p).join("AppData").join("Local")
        }))
        .unwrap_or_else(|| PathBuf::from("."));
    #[cfg(not(target_os = "windows"))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                .join(".local/share")
        });
    base.join("potahtify").join("library.json")
}

fn name(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn supported(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str(),
        "mp3" | "wav" | "ogg" | "flac"
    )
}

// Text-only metadata: do not decode or retain album artwork in the library.
fn read_song_info(path: &Path) -> SongInfo {
    use lofty::{config::ParseOptions, file::TaggedFileExt, probe::Probe, tag::Accessor};
    let mut info = SongInfo {
        title: name(path),
        artist: "Unknown artist".to_owned(),
    };
    let options = ParseOptions::new().read_properties(false).read_cover_art(false);
    if let Ok(file) = Probe::open(path).and_then(|p| p.options(options).read()) {
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            if let Some(value) = tag.title() {
                if !value.trim().is_empty() {
                    info.title = value.trim().to_owned();
                }
            }
            if let Some(value) = tag.artist() {
                if !value.trim().is_empty() {
                    info.artist = value.trim().to_owned();
                }
            }
        }
    }
    info
}

fn song_info(lib: &Library, path: &Path) -> SongInfo {
    lib.overrides.get(path)
        .or_else(|| lib.file_info.get(path))
        .cloned()
        .unwrap_or_else(|| SongInfo {
            title: name(path),
            artist: "Unknown artist".to_owned(),
        })
}

fn refresh(ui: &MainWindow, lib: &Library) {
    let rows: Vec<TrackRow> = lib.paths.iter()
        .enumerate()
        .filter_map(|(index, path)| {
            if lib.favourites_only && !lib.favourites.contains(path) {
                return None;
            }
            let info = song_info(lib, path);
            if !lib.filter.is_empty()
                && !info.title.to_lowercase().contains(&lib.filter)
                && !info.artist.to_lowercase().contains(&lib.filter)
                && !name(path).to_lowercase().contains(&lib.filter)
            {
                return None;
            }
            Some(TrackRow {
                index: index as i32,
                name: info.title.into(),
                artist: info.artist.into(),
                favourite: lib.favourites.contains(path),
            })
        })
        .collect();

    ui.set_tracks(VecModel::from_slice(&rows));
}

fn overrides_path() -> PathBuf {
    library_path().with_file_name("song-info.json")
}

fn load_overrides() -> Result<HashMap<PathBuf, SongInfo>, Box<dyn std::error::Error>> {
    match fs::read(overrides_path()) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(e) => Err(e.into()),
    }
}

fn save_overrides(map: &HashMap<PathBuf, SongInfo>) -> Result<(), Box<dyn std::error::Error>> {
    let path = overrides_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(map)?)?;
    fs::rename(temp, path)?;
    Ok(())
}

fn update_song_info(ui: &MainWindow, lib: &mut Library, index: usize, value: Option<SongInfo>) {
    let Some(path) = lib.paths.get(index).cloned() else { return };
    if let Some(e) = &lib.override_error {
        ui.set_status(format!("Song info file could not be loaded: {e}").into());
        return;
    }
    // Commit the in-memory edit only after the durable save succeeds.
    let mut updated = lib.overrides.clone();
    let reset = value.is_none();
    match value {
        Some(info) => { updated.insert(path.clone(), info); }
        None => { updated.remove(&path); }
    }
    if let Err(e) = save_overrides(&updated) {
        ui.set_status(format!("Song info save failed: {e}").into());
        return;
    }
    lib.overrides = updated;
    if reset {
        lib.file_info.insert(path.clone(), read_song_info(&path));
    }

    if lib.current == Some(index) {
        let info = song_info(lib, &path);
        ui.set_song(info.title.into());
        ui.set_artist(info.artist.into());
    }
    refresh(ui, lib);
    ui.set_editing(false);
    ui.set_status(if reset { "File tags restored".into() } else { "Song info saved".into() });
}

fn favourites_path() -> PathBuf {
    library_path().with_file_name("favourites.json")
}

fn load_favourites() -> Result<HashSet<PathBuf>, Box<dyn std::error::Error>> {
    match fs::read(favourites_path()) {
        Ok(data) => Ok(serde_json::from_slice(&data)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashSet::new()),
        Err(e) => Err(e.into()),
    }
}

fn save_favourites(values: &HashSet<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let path = favourites_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec_pretty(values)?)?;
    fs::rename(temp, path)?;
    Ok(())
}

// Navigation uses the active library (all music or favourites). Search only narrows
// the displayed list. Shuffle keeps a bag of unplayed tracks and a history.
fn queue_indices(lib: &Library) -> Vec<usize> {
    lib.paths.iter().enumerate()
        .filter(|(_, path)| !lib.favourites_only || lib.favourites.contains(*path))
        .map(|(index, _)| index)
        .collect()
}

fn reset_shuffle(lib: &mut Library) {
    lib.shuffle_bag.clear();
    lib.shuffle_history.clear();
    lib.shuffle_ready = false;
}

fn shuffle_seed() -> u64 {
    let time = SystemTime::now().duration_since(UNIX_EPOCH)
        .unwrap_or_default().as_nanos() as u64;
    (time ^ (std::process::id() as u64)).max(1)
}

fn shuffle_random(lib: &mut Library) -> u64 {
    if lib.rng == 0 {
        lib.rng = shuffle_seed();
    }
    // A small non-cryptographic PRNG is sufficient for song ordering.
    lib.rng ^= lib.rng << 13;
    lib.rng ^= lib.rng >> 7;
    lib.rng ^= lib.rng << 17;
    lib.rng
}

fn refill_shuffle(lib: &mut Library, queue: &[usize], new_cycle: bool) {
    lib.shuffle_bag = queue.iter().copied()
        .filter(|index| new_cycle || Some(*index) != lib.current)
        .collect();
    for i in (1..lib.shuffle_bag.len()).rev() {
        let j = (shuffle_random(lib) % (i as u64 + 1)) as usize;
        lib.shuffle_bag.swap(i, j);
    }
    // Avoid immediately replaying the last song when repeat-all starts a new cycle.
    let len = lib.shuffle_bag.len();
    if len > 1 && lib.shuffle_bag.last().copied() == lib.current {
        lib.shuffle_bag.swap(0, len - 1);
    }
    lib.shuffle_ready = true;
}

fn next_index(lib: &mut Library, automatic: bool) -> Option<usize> {
    if automatic && lib.repeat_mode == 2 {
        if let Some(index) = lib.current {
            if index < lib.paths.len() { return Some(index); }
        }
    }
    let queue = queue_indices(lib);
    if queue.is_empty() { return None; }

    if lib.shuffle {
        if !lib.shuffle_ready {
            refill_shuffle(lib, &queue, false);
        }
        if lib.shuffle_bag.is_empty() && lib.repeat_mode == 1 {
            refill_shuffle(lib, &queue, true);
        }
        return lib.shuffle_bag.pop();
    }

    match lib.current.and_then(|current| queue.iter().position(|&index| index == current)) {
        Some(pos) if pos + 1 < queue.len() => Some(queue[pos + 1]),
        Some(_) if lib.repeat_mode == 1 => queue.first().copied(),
        Some(_) => None,
        None => queue.first().copied(),
    }
}

fn previous_index(lib: &mut Library) -> Option<usize> {
    let queue = queue_indices(lib);
    if queue.is_empty() { return None; }
    if lib.shuffle {
        if let Some(index) = lib.shuffle_history.pop() {
            if let Some(current) = lib.current {
                if current != index && !lib.shuffle_bag.contains(&current) && queue.contains(&current) {
                    lib.shuffle_bag.push(current);
                }
            }
            return Some(index);
        }
        return lib.current.filter(|i| queue.contains(i)).or_else(|| queue.first().copied());
    }
    match lib.current.and_then(|current| queue.iter().position(|&index| index == current)) {
        Some(pos) if pos > 0 => Some(queue[pos - 1]),
        Some(_) if lib.repeat_mode == 1 => queue.last().copied(),
        Some(_) => queue.first().copied(),
        None => queue.first().copied(),
    }
}

fn advance(ui: &MainWindow, lib: &mut Library, player: &rodio::Player, automatic: bool) {
    let previous = lib.current;
    if let Some(index) = next_index(lib, automatic) {
        play_at(ui, lib, player, index);
        if lib.shuffle && lib.current == Some(index) && previous != Some(index) {
            if let Some(old) = previous {
                if lib.paths.get(old).is_some_and(|path| !lib.favourites_only || lib.favourites.contains(path)) {
                    // Bound history so a long repeat-all session cannot grow memory indefinitely.
                    if lib.shuffle_history.len() >= 256 {
                        lib.shuffle_history.remove(0);
                    }
                    lib.shuffle_history.push(old);
                }
            }
        }
    } else {
        ui.set_status(if automatic { "Finished".into() } else { "End of queue".into() });
    }
}

fn toggle_favourite(ui: &MainWindow, lib: &mut Library) {
    let Some(path) = lib.current.and_then(|index| lib.paths.get(index)).cloned() else { return };
    if let Some(error) = &lib.favourite_error {
        ui.set_status(format!("Favourites file could not be loaded: {error}").into());
        return;
    }
    let mut updated = lib.favourites.clone();
    let added = if updated.contains(&path) {
        updated.remove(&path);
        false
    } else {
        updated.insert(path);
        true
    };

    if let Err(error) = save_favourites(&updated) {
        ui.set_status(format!("Favourites save failed: {error}").into());
        return;
    }
    lib.favourites = updated;
    if lib.favourites_only { reset_shuffle(lib); }
    ui.set_is_favourite(added);
    refresh(ui, lib);
    ui.set_status(if added { "Added to favourites".into() } else { "Removed from favourites".into() });
}

fn save_library(lib: &Library) -> Result<(), Box<dyn std::error::Error>> {
    let path = library_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, serde_json::to_vec(&lib.paths)?)?;
    fs::rename(temp, path)?;
    Ok(())
}

fn import(ui: &MainWindow, lib: &mut Library, paths: Vec<PathBuf>) {
    let old_len = lib.paths.len();
    for path in paths {
        if supported(&path) && path.is_file() && !lib.paths.contains(&path) {
            lib.file_info.insert(path.clone(), read_song_info(&path));
            lib.paths.push(path);
        }
    }

    if lib.paths.len() != old_len { reset_shuffle(lib); }
    refresh(ui, lib);

    match save_library(lib) {
        Ok(_) => ui.set_status(
            format!("{} songs in your library", lib.paths.len()).into()
        ),
        Err(e) => ui.set_status(
            format!("Library save failed: {e}").into()
        ),
    }
}

fn scan_folder(folder: &Path, paths: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(folder) {
        for entry in entries.flatten() {
            if let Ok(kind) = entry.file_type() {
                if kind.is_dir() {
                    scan_folder(&entry.path(), paths);
                } else if kind.is_file() && supported(&entry.path()) {
                    paths.push(entry.path());
                }
            }
        }
    }
}

fn format_time(seconds: f32) -> SharedString {
    let value = seconds.max(0.0) as u64;
    format!("{}:{:02}", value / 60, value % 60).into()
}


fn read_metadata(path: &std::path::Path)
    -> (String, String, Option<slint::Image>)
{
    use lofty::file::TaggedFileExt;
    use lofty::tag::Accessor;

    let mut title = name(path);
    let mut artist = String::from("Unknown artist");
    let mut cover = None;

    if let Ok(file) = lofty::read_from_path(path) {
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            if let Some(value) = tag.title() {
                if !value.trim().is_empty() {
                    title = value.trim().to_owned();
                }
            }

            if let Some(value) = tag.artist() {
                if !value.trim().is_empty() {
                    artist = value.trim().to_owned();
                }
            }

            if let Some(picture) = tag.pictures().first() {
                if let Ok(img) = image::load_from_memory(picture.data()) {
                    let img = img.thumbnail(320, 320).into_rgba8();

                    let buffer = slint::SharedPixelBuffer::<
                        slint::Rgba8Pixel
                    >::clone_from_slice(
                        img.as_raw(),
                        img.width(),
                        img.height()
                    );

                    cover = Some(slint::Image::from_rgba8(buffer));
                }
            }
        }
    }

    (title, artist, cover)
}

fn play_at(
    ui: &MainWindow,
    lib: &mut Library,
    player: &rodio::Player,
    index: usize
) {
    let Some(path) = lib.paths.get(index) else { return };

    let source = fs::File::open(path)
        .map_err(|e| e.to_string())
        .and_then(|f| rodio::Decoder::try_from(f).map_err(|e| e.to_string()));

    match source {
        Ok(source) => {
            let duration = source.total_duration()
                .map(|d| d.as_secs_f32())
                .unwrap_or(0.0);

            player.clear();
            player.append(source);
            player.play();

            let (title, artist, cover) = read_metadata(path);
            lib.file_info.insert(path.clone(), SongInfo { title, artist });
            let info = song_info(lib, path);

            ui.set_song(info.title.into());
            ui.set_artist(info.artist.into());
            ui.set_has_cover(cover.is_some());
            ui.set_cover(cover.unwrap_or_default());
            refresh(ui, lib);
            ui.set_selected(index as i32);
            ui.set_is_favourite(lib.favourites.contains(path));
            ui.set_total(duration);
            ui.set_duration(format_time(duration));
            ui.set_position(0.0);
            ui.set_elapsed("0:00".into());
            ui.set_playing(true);
            ui.set_status("Playing local music".into());
            lib.current = Some(index);
        }
        Err(e) => ui.set_status(format!("Playback error: {e}").into()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let result = run();
    #[cfg(target_os = "windows")]
    if let Err(error) = &result {
        let _ = rfd::MessageDialog::new()
            .set_title("Potahtify could not start")
            .set_description(error.to_string())
            .set_level(rfd::MessageLevel::Error)
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
    result
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let stream = rodio::DeviceSinkBuilder::open_default_sink()?;
    let player = Rc::new(rodio::Player::connect_new(stream.mixer()));
    player.set_volume(0.5);

    let paths = fs::read(library_path())
        .ok()
        .and_then(|data| serde_json::from_slice::<Vec<PathBuf>>(&data).ok())
        .unwrap_or_default();

    let file_info = paths.iter()
        .map(|path| (path.clone(), read_song_info(path)))
        .collect();
    let (overrides, override_error) = match load_overrides() {
        Ok(map) => (map, None),
        Err(e) => (HashMap::new(), Some(e.to_string())),
    };
    let (favourites, favourite_error) = match load_favourites() {
        Ok(values) => (values, None),
        Err(e) => (HashSet::new(), Some(e.to_string())),
    };
    let library = Rc::new(RefCell::new(Library {
        paths,
        file_info,
        overrides,
        override_error,
        favourites,
        favourite_error,
        ..Default::default()
    }));

    slint::BackendSelector::new().select()?;
    #[cfg(target_os = "linux")]
    slint::set_xdg_app_id("io.potahto.Potahtify")?;
    let ui = MainWindow::new()?;
    refresh(&ui, &library.borrow());
    {
        let lib = library.borrow();
        if let Some(e) = &lib.override_error {
            ui.set_status(format!("Song info load failed: {e}").into());
        } else if let Some(e) = &lib.favourite_error {
            ui.set_status(format!("Favourites load failed: {e}").into());
        } else if !lib.paths.is_empty() {
            ui.set_status(format!("{} songs in your library", lib.paths.len()).into());
        }
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_switch_library(move |only| {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                if lib.favourites_only != only { reset_shuffle(&mut lib); }
                lib.favourites_only = only;
                ui.set_favourites_only(only);
                refresh(&ui, &lib);
                let count = queue_indices(&lib).len();
                ui.set_status(if only {
                    format!("{count} favourite songs").into()
                } else {
                    format!("{count} songs in your library").into()
                });
            }
        });
    }
    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_toggle_favourite(move || {
            if let Some(ui) = weak.upgrade() {
                toggle_favourite(&ui, &mut lib.borrow_mut());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_toggle_shuffle(move || {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                lib.shuffle = !lib.shuffle;
                reset_shuffle(&mut lib);
                ui.set_shuffle_enabled(lib.shuffle);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_cycle_repeat(move || {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                lib.repeat_mode = (lib.repeat_mode + 1) % 3;
                ui.set_repeat_mode(lib.repeat_mode);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_save_song_info(move |index, title, artist| {
            if let Some(ui) = weak.upgrade() {
                let title = title.trim().to_owned();
                if title.is_empty() {
                    ui.set_status("Please enter a song title".into());
                    return;
                }
                let artist = artist.trim().to_owned();
                let artist = if artist.is_empty() { "Unknown artist".to_owned() } else { artist };
                update_song_info(&ui, &mut lib.borrow_mut(), index as usize, Some(SongInfo { title, artist }));
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        ui.on_restore_song_info(move |index| {
            if let Some(ui) = weak.upgrade() {
                update_song_info(&ui, &mut lib.borrow_mut(), index as usize, None);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();

        ui.on_import_files(move || {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Music", &["mp3", "wav", "ogg", "flac"])
                .pick_files()
            {
                if let Some(ui) = weak.upgrade() {
                    import(&ui, &mut lib.borrow_mut(), files);
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();

        ui.on_import_folder(move || {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                let mut paths = Vec::new();
                scan_folder(&folder, &mut paths);
                paths.sort();

                if let Some(ui) = weak.upgrade() {
                    import(&ui, &mut lib.borrow_mut(), paths);
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();

        ui.on_filter(move |value| {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                lib.filter = value.to_lowercase();
                refresh(&ui, &lib);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        let audio = player.clone();

        ui.on_play_track(move |index| {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                reset_shuffle(&mut lib);
                play_at(&ui, &mut lib, &audio, index as usize);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        let audio = player.clone();

        ui.on_toggle_play(move || {
            if let Some(ui) = weak.upgrade() {
                if audio.empty() {
                    let mut lib = lib.borrow_mut();
                    let queue = queue_indices(&lib);
                    if let Some(index) = lib.current.filter(|i| queue.contains(i)) {
                        play_at(&ui, &mut lib, &audio, index);
                    } else {
                        advance(&ui, &mut lib, &audio, false);
                    }
                } else if audio.is_paused() {
                    audio.play();
                    ui.set_playing(true);
                } else {
                    audio.pause();
                    ui.set_playing(false);
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        let audio = player.clone();

        ui.on_previous(move || {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                if let Some(index) = previous_index(&mut lib) {
                    play_at(&ui, &mut lib, &audio, index);
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let lib = library.clone();
        let audio = player.clone();

        ui.on_next(move || {
            if let Some(ui) = weak.upgrade() {
                let mut lib = lib.borrow_mut();
                advance(&ui, &mut lib, &audio, false);
            }
        });
    }

    {
        let audio = player.clone();

        ui.on_change_volume(move |v| {
            audio.set_volume(v);
        });
    }

    {
        let weak = ui.as_weak();
        let audio = player.clone();

        ui.on_seek(move |seconds| {
            if let Err(error) = audio.try_seek(
                Duration::from_secs_f32(seconds.max(0.0))
            ) {
                if let Some(ui) = weak.upgrade() {
                    ui.set_status(format!("Seek error: {error}").into());
                }
            }
        });
    }

    let timer = slint::Timer::default();

    {
        let weak = ui.as_weak();
        let audio = player.clone();
        let lib = library.clone();

        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(500),
            move || {
                if let Some(ui) = weak.upgrade() {
                    if audio.empty() {
                        if ui.get_playing() {
                            ui.set_playing(false);
                            let mut lib = lib.borrow_mut();
                            advance(&ui, &mut lib, &audio, true);
                        }
                    } else {
                        let pos = audio.get_pos().as_secs_f32();
                        ui.set_position(pos);
                        ui.set_elapsed(format_time(pos));
                    }
                }
            },
        );
    }

    let rpc_timer = slint::Timer::default();

    {
        let weak = ui.as_weak();
        let mut rpc = DiscordIpcClient::new("1584864879901151285");
        let mut connected = false;
        let mut last_song = String::new();

        rpc_timer.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(2),
            move || {
                let Some(ui) = weak.upgrade() else { return };

                if !connected {
                    connected = rpc.connect().is_ok();
                    if !connected { return; }
                }

                let song = if ui.get_playing() {
                    ui.get_song().to_string()
                } else {
                    String::new()
                };

                let artist = ui.get_artist().to_string();
    let presence_key = if song.is_empty() {
        String::new()
    } else {
        format!("{} - {}", song, artist)
    };

    if presence_key != last_song {
                    let result = if song.is_empty() {
                        rpc.clear_activity()
                    } else {
                        rpc.set_activity(
                            activity::Activity::new()
                                .activity_type(activity::ActivityType::Listening)
                                .details(&song)
                                .state(&artist)
    .assets(
        activity::Assets::new()
            .large_image("lavender_potato_music_icon")
            .large_text("Potahtify - Offline Music")
    )
                        )
                    };

                    if result.is_ok() {
                        last_song = presence_key;
                    } else {
                        let _ = rpc.close();
                        connected = false;
                        last_song.clear();
                    }
                }
            },
        );
    }

    ui.run()?;
    Ok(())
}
