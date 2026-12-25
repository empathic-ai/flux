//! The project's icons: one name per use, drawn from MingCute (Apache 2.0,
//! version 3.1.0; see `assets/icons/LICENSE-mingcute`) in two styles that
//! share their shapes. `Filled` is the default; `Regular` (2 px outlines) is
//! for quiet or unselected states.
//!
//! Files live in `assets/icons/filled/<name>.svg` and
//! `assets/icons/regular/<name>.svg`. To point one icon somewhere else, add
//! one line to [`OVERRIDES`]: back to its old PNG with `Source::Legacy`, or
//! to your own file in `assets/icons/custom/` with `Source::Custom`.
//!
//! Draw icons with the builder's `icon_image`, which tints them to any
//! colour (Bevy Native masks the SVG with the colour).

/// Where an icon's image comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The MingCute file vendored for this icon (the default).
    MingCute,
    /// The icon's previous PNG in `assets/icons/`, where it had one.
    Legacy,
    /// A file of your own in `assets/icons/custom/`, such as `vote.svg`.
    /// Give it the same 24 px grid; SVGs tint like MingCute ones.
    Custom(&'static str),
}

/// Icons drawn from somewhere other than MingCute, one line each. For example:
///
/// ```ignore
/// (Icon::Home, Source::Legacy),
/// (Icon::Proposal, Source::Custom("proposal.svg")),
/// ```
pub const OVERRIDES: &[(Icon, Source)] = &[
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconStyle { Filled, Regular }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Home,
    Back,
    Close,
    Menu,
    More,
    Search,
    Settings,
    Alerts,
    Profile,
    SignIn,
    SignOut,
    Expand,
    OpenOutside,
    Refresh,
    Undo,
    Filter,
    Apps,
    Sidebar,
    New,
    NewRound,
    Edit,
    Delete,
    Copy,
    Share,
    Send,
    Upload,
    Download,
    Attach,
    Link,
    Done,
    DoneRound,
    Bookmark,
    Like,
    Report,
    Show,
    Hide,
    Locked,
    /// Anyone, anywhere.
    Globe,
    Star,
    Welcome,
    SignInKey,
    IdCheck,
    Handle,
    Server,
    Bluesky,
    VerifiedHuman,
    Fingerprint,
    PrivateSpace,
    Continue,
    Agent,
    AiLabel,
    AgentChat,
    Thinking,
    ModelChoice,
    Tools,
    Action,
    Provider,
    CodeAgent,
    Usage,
    Billing,
    Credits,
    Mic,
    Stop,
    AddImage,
    Feed,
    Comments,
    Repost,
    Quote,
    Play,
    Topic,
    Event,
    Place,
    Time,
    Trending,
    Video,
    Organization,
    Members,
    Assembly,
    Charter,
    Rules,
    Maintainer,
    Proposal,
    Delegate,
    Quorum,
    Decision,
    CodeReview,
    Fork,
    History,
    Agreement,
    Theme,
    DarkMode,
    LightMode,
    Language,
    Privacy,
    ExportData,
    Devices,
    Backup,
    // Pictures that a block can show, named after what they look like.
    Fist,
    Hand,
    Victory,
    Scissors,
    Circle,
    Dice,
    MicOff,
    Speaker,
    SpeakerOff,
    Call,
    HangUp,
    Headphones,
    LiveRoom,
    Audio,
    LinkedApps,
    Google,
    Discord,
    Instagram,
    Github,
    Spotify,
    VrHeadset,
    Glasses,
    QrCode,
    Wifi,
    Bluetooth,
    Battery,
    Hardware,
    Music,
    NothingNew,
    Files,
}

use Icon::*;

/// (icon, file name, MingCute source name, previous PNG)
const ICONS: &[(Icon, &str, &str, Option<&str>)] = &[
    (Home, "home", "home-4", Some("Home.png")),
    (Back, "back", "left", Some("Left Arrow.png")),
    (Close, "close", "close", None),
    (Menu, "menu", "menu", Some("Menu.png")),
    (More, "more", "more-1", None),
    (Search, "search", "search-2", Some("Search.png")),
    (Settings, "settings", "settings-3", Some("Settings.png")),
    (Alerts, "alerts", "notification", None),
    (Profile, "profile", "user-3", Some("profile.png")),
    (SignIn, "sign-in", "enter-door", None),
    (SignOut, "sign-out", "exit", Some("Logout.png")),
    (Expand, "expand", "down", None),
    (OpenOutside, "open-outside", "external-link", None),
    (Refresh, "refresh", "refresh-1", None),
    // Drawn for this set, on the same grid.
    (Undo, "undo", "", None),
    (Filter, "filter", "filter-2", None),
    (Apps, "apps", "grid", Some("Tabs.png")),
    (Sidebar, "sidebar", "sidebar-left", None),
    (New, "new", "add", Some("Plus.png")),
    (NewRound, "new-round", "add-circle", None),
    (Edit, "edit", "edit-2", None),
    (Delete, "delete", "delete-2", None),
    (Copy, "copy", "copy-2", None),
    (Share, "share", "share-2", None),
    (Send, "send", "send-plane", None),
    (Upload, "upload", "upload-2", None),
    (Download, "download", "download-2", None),
    (Attach, "attach", "attachment", None),
    (Link, "link", "link", None),
    (Done, "done", "check", None),
    (DoneRound, "done-round", "check-circle", None),
    (Bookmark, "bookmark", "bookmark", None),
    (Like, "like", "heart", Some("Heart.png")),
    (Report, "report", "flag-1", None),
    (Show, "show", "eye-2", None),
    (Hide, "hide", "eye-close", None),
    (Locked, "locked", "lock", None),
    (Globe, "globe", "globe", None),
    (Star, "star", "star", None),
    (Welcome, "welcome", "sparkles", None),
    (SignInKey, "sign-in-key", "key-2", None),
    (IdCheck, "id-check", "idcard", None),
    (Handle, "handle", "at", None),
    (Server, "server", "globe", None),
    (Bluesky, "bluesky", "bluesky-social", None),
    (VerifiedHuman, "verified-human", "safety-certificate", None),
    (Fingerprint, "fingerprint", "fingerprint", None),
    (PrivateSpace, "private-space", "door", None),
    (Continue, "continue", "arrow-right", None),
    (Agent, "agent", "robot", Some("Bot.png")),
    (AiLabel, "ai-label", "ai", None),
    (AgentChat, "agent-chat", "chat-1-ai", None),
    (Thinking, "thinking", "brain", None),
    (ModelChoice, "model-choice", "brain-cog", None),
    (Tools, "tools", "tool", None),
    (Action, "action", "lightning", None),
    (Provider, "provider", "plugin", Some("Plugin.png")),
    (CodeAgent, "code-agent", "terminal-box", None),
    (Usage, "usage", "dashboard-3", None),
    (Billing, "billing", "bank-card", None),
    (Credits, "credits", "coin", None),
    (Mic, "mic", "mic", Some("microphone.png")),
    (Stop, "stop", "stop-circle", None),
    (AddImage, "add-image", "pic", Some("Image.png")),
    (Feed, "feed", "news", None),
    (Comments, "comments", "chat-3", None),
    (Repost, "repost", "repeat", None),
    (Quote, "quote", "quote-left", None),
    (Play, "play", "play", None),
    (Topic, "topic", "hashtag", None),
    (Event, "event", "calendar-2", None),
    (Place, "place", "location", None),
    (Time, "time", "time", None),
    (Trending, "trending", "trending-up", None),
    (Video, "video", "video-camera", Some("Video.png")),
    (Organization, "organization", "government", None),
    (Members, "members", "group", Some("Group.png")),
    (Assembly, "assembly", "group-3", None),
    (Charter, "charter", "book-open-text", None),
    (Rules, "rules", "balance", None),
    (Maintainer, "maintainer", "vip-2", None),
    (Proposal, "proposal", "file-pen", Some("Files.png")),
    (Delegate, "delegate", "share-forward", None),
    (Quorum, "quorum", "chart-pie", None),
    (Decision, "decision", "hammer", None),
    (CodeReview, "code-review", "git-pull-request", None),
    (Fork, "fork", "git-fork", None),
    (History, "history", "history", None),
    (Agreement, "agreement", "handshake", None),
    (Theme, "theme", "palette", Some("Glasses.png")),
    (DarkMode, "dark-mode", "moon", None),
    (LightMode, "light-mode", "sun", None),
    (Language, "language", "translate", None),
    (Privacy, "privacy", "shield", None),
    (ExportData, "export-data", "file-export", None),
    (Devices, "devices", "device", Some("Devices.png")),
    (Backup, "backup", "database-backup", None),
    (Fist, "fist", "hand-fist", None),
    (Hand, "hand", "hand", None),
    (Victory, "victory", "finger-victory", None),
    (Scissors, "scissors", "scissors", None),
    (Circle, "circle", "round", None),
    (Dice, "dice", "dices", None),
    (MicOff, "mic-off", "mic-off", None),
    (Speaker, "speaker", "volume", Some("SoundOn.png")),
    (SpeakerOff, "speaker-off", "volume-off", None),
    (Call, "call", "phone", Some("Phone.png")),
    (HangUp, "hang-up", "phone-off", None),
    (Headphones, "headphones", "headphone", None),
    (LiveRoom, "live-room", "tv-tower", None),
    (Audio, "audio", "audio-waveform", None),
    (LinkedApps, "linked-apps", "plugin-2", None),
    (Google, "google", "google", Some("Google.png")),
    (Discord, "discord", "discord", Some("Discord.png")),
    (Instagram, "instagram", "instagram", Some("Instagram.png")),
    (Github, "github", "github", None),
    (Spotify, "spotify", "spotify", None),
    (VrHeadset, "vr-headset", "cardboard-vr", None),
    (Glasses, "glasses", "eyeglass", Some("Glasses.png")),
    (QrCode, "qr-code", "qrcode", Some("QR.png")),
    (Wifi, "wifi", "wifi", Some("Wifi.png")),
    (Bluetooth, "bluetooth", "bluetooth", None),
    (Battery, "battery", "battery-3", None),
    (Hardware, "hardware", "chip", None),
    (Music, "music", "music-2", Some("Music.png")),
    (NothingNew, "nothing-new", "inbox", None),
    (Files, "files", "folder", Some("Files.png")),
];

impl Icon {
    fn entry(self) -> &'static (Icon, &'static str, &'static str, Option<&'static str>) {
        ICONS.iter().find(|entry| entry.0 == self).expect("every icon has an entry")
    }

    /// The short name files and screen scripts use, e.g. `members`.
    pub fn name(self) -> &'static str { self.entry().1 }

    /// The icon's previous PNG, if it had one.
    pub fn legacy_file(self) -> Option<&'static str> { self.entry().3 }

    pub fn source(self) -> Source {
        OVERRIDES.iter().find(|(icon, _)| *icon == self).map(|(_, source)| *source).unwrap_or(Source::MingCute)
    }

    /// The image path to draw, after any override.
    pub fn path(self, style: IconStyle) -> String {
        match (self.source(), self.legacy_file()) {
            (Source::Legacy, Some(file)) => format!("assets/icons/{file}"),
            (Source::Custom(file), _) => format!("assets/icons/custom/{file}"),
            _ => format!("assets/icons/{}/{}.svg", match style { IconStyle::Filled => "filled", IconStyle::Regular => "regular" }, self.name()),
        }
    }

    /// Whether the image is a one-colour shape that can be tinted (an SVG),
    /// rather than a picture such as a legacy PNG.
    pub fn tintable(self) -> bool { !matches!(self.source(), Source::Legacy if self.legacy_file().is_some()) }

    /// Look an icon up by its short name (`members`) or an older name
    /// (`Group`), as screen scripts and saved data may use either.
    pub fn from_name(name: &str) -> Option<Icon> {
        let lower = name.to_ascii_lowercase();
        ICONS.iter().find(|entry| entry.1 == lower)
            .or_else(|| ICONS.iter().find(|entry| entry.3.is_some_and(|png| png.trim_end_matches(".png").eq_ignore_ascii_case(name))))
            .map(|entry| entry.0)
    }

    pub fn all() -> impl Iterator<Item = Icon> { ICONS.iter().map(|entry| entry.0) }
}

/// Whether `path` is one of the set's one-colour SVGs (or a custom one).
pub fn is_set_file(path: &str) -> bool {
    path.ends_with(".svg") && ["filled/", "regular/", "custom/"].iter().any(|folder| path.contains(&format!("assets/icons/{folder}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_one_entry_and_a_file_name() {
        let mut names = std::collections::BTreeSet::new();
        for icon in Icon::all() {
            assert!(names.insert(icon.name()), "{icon:?} repeats a file name");
            assert!(icon.name().bytes().all(|b| b.is_ascii_lowercase() || b == b'-'), "{icon:?}");
        }
    }

    #[test]
    fn paths_follow_the_style_and_overrides() {
        assert_eq!(Home.path(IconStyle::Filled), "assets/icons/filled/home.svg");
        assert_eq!(Home.path(IconStyle::Regular), "assets/icons/regular/home.svg");
        assert_eq!(Icon::from_name("Group"), Some(Members));
        assert_eq!(Icon::from_name("members"), Some(Members));
        assert_eq!(Icon::from_name("Files"), Some(Files));
        assert_eq!(Icon::from_name("Glasses"), Some(Glasses));
        assert_eq!(Icon::from_name("nope"), None);
    }

    #[test]
    fn the_vendored_files_exist() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icons");
        if !assets.is_dir() { return; } // flux built outside the Empathic workspace
        for icon in Icon::all() {
            for style in ["filled", "regular"] {
                assert!(assets.join(style).join(format!("{}.svg", icon.name())).is_file(), "{icon:?} {style}");
            }
            if let Some(file) = icon.legacy_file() { assert!(assets.join(file).is_file(), "{file}"); }
        }
    }

    #[test]
    fn only_set_svgs_count_as_one_colour() {
        for icon in Icon::all().filter(|icon| icon.tintable()) { assert!(is_set_file(&icon.path(IconStyle::Filled))); }
        for path in ["assets/icons/User.png", "assets/images/photo.svg", "assets/icons/Loader.gif"] { assert!(!is_set_file(path), "{path}"); }
    }
}
