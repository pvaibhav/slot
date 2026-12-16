use crate::bitmaps::{button_legend, ButtonLegend};
use crate::draw::{Canvas, Draw, TexId, OUT_H, OUT_W};
use crate::icon::{Icon, WARNING_INK};
use crate::plate::{blit, word_face, word_ink, UndoFace, CAP_GAP, HINT_EDGE};
use crate::power_menu::{MENU_H, MENU_INK, MENU_PAD, MENU_PX};
use crate::slot_chrome::{opening, MOUTH_H};
use crate::text;
use slot_store::{CarouselAction, GameButton, Shortcut};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickRow {
    FastForward,
    FastForwardSound,
    Screen,
    Rumble,
    DateTime,
    About,
    GbaShader,
    GbShader,
    GbaColourCorrection,
    GbColourCorrection,
    Game,
    ResumePowerOn,
    Rewind,
    GbPalette,
    Theme,
    Wallpaper,
    Recents,
    ShelfMode,
    ShowTitles,
    KidMode,
    KidShelf,
    WallpaperTint,
    GbcShader,
    GbcColourCorrection,
    Resume,
    States,
    Screenshots,
    Settings,
    ExitGame,
    UndoReset,
    PlayScreen,
    PlayGameplay,
    Shader,
    ColourCorrection,
    Palette,
    ScreenGba,
    GbBezel,
    GbcBezel,
    Bezel,
    GbaBezel,
    ScreenGbc,
    ScreenGb,
    General,
    ShelfPrev,
    ShelfNext,
    ShelfFavorite,
    ShelfForget,
    CollPrev,
    CollNext,
    PlayControls,
    Shortcuts,
    GameUp,
    GameDown,
    GameLeft,
    GameRight,
    GameA,
    GameB,
    GameSelect,
    GameStart,
    GameL,
    GameR,
    GameTurboA,
    GameTurboB,
    ScSave,
    ScLoad,
    ScScreenshot,
    ScBrightUp,
    ScBrightDown,
    ScBlueDown,
    ScBlueUp,
    ScColour,
    ScPaletteBack,
    ScPaletteNext,
    ScShaderNext,
    ScShaderBack,
    ScFastForward,
    ScFastForwardToggle,
    ScRewind,
    ScSunlightUp,
    ScSunlightDown,
    ScReset,
    LidOff,
    FetchArt,
    #[cfg(feature = "nds")]
    FetchBoxArt,
    Controls,
    ControlsShelf,
    ControlsCollections,
    ControlsInGame,
    LeftStick,
    ScreenGeneral,
    Brightness,
    BlueLight,
    Saturation,
    Contrast,
    PlayBrightness,
    PlayBlueLight,
    PlaySaturation,
    PlayContrast,
    ResumeInsert,
    UndoSave,
    UndoLoad,
    GbaScale,
    GbScale,
    GbStretch,
    GbcScale,
    GbcStretch,
    Scale,
    Stretch,
    GbaBlending,
    GbcBlending,
    GbBlending,
    Blending,
    Cheats,
    CheatList,
    GbModel,
    Model,
    Guide,
    ScGuide,
    Network,
    Wifi,
    WifiPower,
    Networks,
    CheckUpdates,
    Server,
    Romm,
    Nickname,
    RommProtocol,
    RommServer,
    RommPort,
    RommSelfSigned,
    RommPair,
    RommStatus,
    RommPairedServer,
    RommDisconnect,
    GbaOverlay,
    GbOverlay,
    GbcOverlay,
    Overlay,
    GbaReflection,
    GbReflection,
    GbcReflection,
    Reflection,
    BatteryDisplay,
    System,
    RefreshRate,
}

impl QuickRow {
    pub const ALL: [QuickRow; 144 + cfg!(feature = "nds") as usize] = [
        QuickRow::FastForward,
        QuickRow::FastForwardSound,
        QuickRow::Screen,
        QuickRow::Rumble,
        QuickRow::DateTime,
        QuickRow::About,
        QuickRow::GbaShader,
        QuickRow::GbShader,
        QuickRow::GbaColourCorrection,
        QuickRow::GbColourCorrection,
        QuickRow::Game,
        QuickRow::ResumePowerOn,
        QuickRow::Rewind,
        QuickRow::GbPalette,
        QuickRow::Theme,
        QuickRow::Wallpaper,
        QuickRow::Recents,
        QuickRow::ShelfMode,
        QuickRow::ShowTitles,
        QuickRow::KidMode,
        QuickRow::KidShelf,
        QuickRow::WallpaperTint,
        QuickRow::GbcShader,
        QuickRow::GbcColourCorrection,
        QuickRow::Resume,
        QuickRow::States,
        QuickRow::Screenshots,
        QuickRow::Settings,
        QuickRow::ExitGame,
        QuickRow::UndoReset,
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::Shader,
        QuickRow::ColourCorrection,
        QuickRow::Palette,
        QuickRow::ScreenGba,
        QuickRow::GbBezel,
        QuickRow::GbcBezel,
        QuickRow::Bezel,
        QuickRow::GbaBezel,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
        QuickRow::General,
        QuickRow::ShelfPrev,
        QuickRow::ShelfNext,
        QuickRow::ShelfFavorite,
        QuickRow::ShelfForget,
        QuickRow::CollPrev,
        QuickRow::CollNext,
        QuickRow::PlayControls,
        QuickRow::Shortcuts,
        QuickRow::GameUp,
        QuickRow::GameDown,
        QuickRow::GameLeft,
        QuickRow::GameRight,
        QuickRow::GameA,
        QuickRow::GameB,
        QuickRow::GameSelect,
        QuickRow::GameStart,
        QuickRow::GameL,
        QuickRow::GameR,
        QuickRow::GameTurboA,
        QuickRow::GameTurboB,
        QuickRow::ScSave,
        QuickRow::ScLoad,
        QuickRow::ScScreenshot,
        QuickRow::ScBrightUp,
        QuickRow::ScBrightDown,
        QuickRow::ScBlueDown,
        QuickRow::ScBlueUp,
        QuickRow::ScColour,
        QuickRow::ScPaletteBack,
        QuickRow::ScPaletteNext,
        QuickRow::ScShaderNext,
        QuickRow::ScShaderBack,
        QuickRow::ScFastForward,
        QuickRow::ScFastForwardToggle,
        QuickRow::ScRewind,
        QuickRow::ScSunlightUp,
        QuickRow::ScSunlightDown,
        QuickRow::ScReset,
        QuickRow::LidOff,
        QuickRow::FetchArt,
        #[cfg(feature = "nds")]
        QuickRow::FetchBoxArt,
        QuickRow::Controls,
        QuickRow::ControlsShelf,
        QuickRow::ControlsCollections,
        QuickRow::ControlsInGame,
        QuickRow::LeftStick,
        QuickRow::ScreenGeneral,
        QuickRow::Brightness,
        QuickRow::BlueLight,
        QuickRow::Saturation,
        QuickRow::Contrast,
        QuickRow::PlayBrightness,
        QuickRow::PlayBlueLight,
        QuickRow::PlaySaturation,
        QuickRow::PlayContrast,
        QuickRow::ResumeInsert,
        QuickRow::UndoSave,
        QuickRow::UndoLoad,
        QuickRow::GbaScale,
        QuickRow::GbScale,
        QuickRow::GbStretch,
        QuickRow::GbcScale,
        QuickRow::GbcStretch,
        QuickRow::Scale,
        QuickRow::Stretch,
        QuickRow::GbaBlending,
        QuickRow::GbcBlending,
        QuickRow::GbBlending,
        QuickRow::Blending,
        QuickRow::Cheats,
        QuickRow::CheatList,
        QuickRow::GbModel,
        QuickRow::Model,
        QuickRow::Guide,
        QuickRow::ScGuide,
        QuickRow::Network,
        QuickRow::Wifi,
        QuickRow::WifiPower,
        QuickRow::Networks,
        QuickRow::CheckUpdates,
        QuickRow::Server,
        QuickRow::Romm,
        QuickRow::Nickname,
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
        QuickRow::GbaOverlay,
        QuickRow::GbOverlay,
        QuickRow::GbcOverlay,
        QuickRow::Overlay,
        QuickRow::GbaReflection,
        QuickRow::GbReflection,
        QuickRow::GbcReflection,
        QuickRow::Reflection,
        QuickRow::BatteryDisplay,
        QuickRow::System,
        QuickRow::RefreshRate,
    ];

    pub const MAIN: [QuickRow; 6] = [
        QuickRow::General,
        QuickRow::Game,
        QuickRow::Controls,
        QuickRow::Screen,
        QuickRow::Network,
        QuickRow::System,
    ];

    pub const GENERAL: [QuickRow; 8] = [
        QuickRow::Theme,
        QuickRow::Wallpaper,
        QuickRow::WallpaperTint,
        QuickRow::ShelfMode,
        QuickRow::Recents,
        QuickRow::ShowTitles,
        QuickRow::KidMode,
        QuickRow::KidShelf,
    ];

    pub const SYSTEM: [QuickRow; 7] = [
        QuickRow::Wifi,
        QuickRow::DateTime,
        QuickRow::Nickname,
        QuickRow::LidOff,
        QuickRow::BatteryDisplay,
        QuickRow::CheckUpdates,
        QuickRow::About,
    ];

    pub const WIFI: [QuickRow; 2] = [QuickRow::WifiPower, QuickRow::Networks];

    pub const NETWORK: [QuickRow; 3 + cfg!(feature = "nds") as usize] = [
        QuickRow::Server,
        QuickRow::Romm,
        QuickRow::FetchArt,
        #[cfg(feature = "nds")]
        QuickRow::FetchBoxArt,
    ];

    pub const ROMM: [QuickRow; 8] = [
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
    ];

    pub const ROMM_SETUP: [QuickRow; 5] = [
        QuickRow::RommProtocol,
        QuickRow::RommServer,
        QuickRow::RommPort,
        QuickRow::RommSelfSigned,
        QuickRow::RommPair,
    ];

    pub const ROMM_PAIRED: [QuickRow; 3] = [
        QuickRow::RommStatus,
        QuickRow::RommPairedServer,
        QuickRow::RommDisconnect,
    ];

    pub const CONTROL_PAGES: [QuickRow; 4] = [
        QuickRow::ControlsShelf,
        QuickRow::ControlsCollections,
        QuickRow::Shortcuts,
        QuickRow::ControlsInGame,
    ];

    pub const SHELF_KEYS: [QuickRow; 4] = [
        QuickRow::ShelfPrev,
        QuickRow::ShelfNext,
        QuickRow::ShelfFavorite,
        QuickRow::ShelfForget,
    ];

    pub const COLLECTION_KEYS: [QuickRow; 2] = [QuickRow::CollPrev, QuickRow::CollNext];

    pub const CONTROLS: [QuickRow; 12] = [
        QuickRow::GameUp,
        QuickRow::GameDown,
        QuickRow::GameLeft,
        QuickRow::GameRight,
        QuickRow::GameA,
        QuickRow::GameB,
        QuickRow::GameSelect,
        QuickRow::GameStart,
        QuickRow::GameL,
        QuickRow::GameR,
        QuickRow::GameTurboA,
        QuickRow::GameTurboB,
    ];

    pub const SHORTCUTS: [QuickRow; 19] = [
        QuickRow::ScSave,
        QuickRow::ScLoad,
        QuickRow::ScReset,
        QuickRow::ScRewind,
        QuickRow::ScFastForward,
        QuickRow::ScFastForwardToggle,
        QuickRow::ScScreenshot,
        QuickRow::ScGuide,
        QuickRow::ScBrightDown,
        QuickRow::ScBrightUp,
        QuickRow::ScBlueDown,
        QuickRow::ScBlueUp,
        QuickRow::ScColour,
        QuickRow::ScPaletteBack,
        QuickRow::ScPaletteNext,
        QuickRow::ScShaderBack,
        QuickRow::ScShaderNext,
        QuickRow::ScSunlightDown,
        QuickRow::ScSunlightUp,
    ];

    pub const SCREEN: [QuickRow; 4] = [
        QuickRow::ScreenGeneral,
        QuickRow::ScreenGba,
        QuickRow::ScreenGbc,
        QuickRow::ScreenGb,
    ];

    pub const SCREEN_GENERAL: [QuickRow; 5] = [
        QuickRow::Brightness,
        QuickRow::BlueLight,
        QuickRow::Saturation,
        QuickRow::Contrast,
        QuickRow::RefreshRate,
    ];

    pub const SCREEN_GBA: [QuickRow; 7] = [
        QuickRow::GbaShader,
        QuickRow::GbaOverlay,
        QuickRow::GbaColourCorrection,
        QuickRow::GbaBlending,
        QuickRow::GbaBezel,
        QuickRow::GbaReflection,
        QuickRow::GbaScale,
    ];

    pub const SCREEN_GBC: [QuickRow; 8] = [
        QuickRow::GbcShader,
        QuickRow::GbcOverlay,
        QuickRow::GbcColourCorrection,
        QuickRow::GbcBlending,
        QuickRow::GbcBezel,
        QuickRow::GbcReflection,
        QuickRow::GbcScale,
        QuickRow::GbcStretch,
    ];

    pub const SCREEN_GB: [QuickRow; 10] = [
        QuickRow::GbShader,
        QuickRow::GbModel,
        QuickRow::GbOverlay,
        QuickRow::GbColourCorrection,
        QuickRow::GbBlending,
        QuickRow::GbPalette,
        QuickRow::GbBezel,
        QuickRow::GbReflection,
        QuickRow::GbScale,
        QuickRow::GbStretch,
    ];

    pub const GAME: [QuickRow; 7] = [
        QuickRow::FastForward,
        QuickRow::FastForwardSound,
        QuickRow::Rewind,
        QuickRow::Rumble,
        QuickRow::LeftStick,
        QuickRow::ResumeInsert,
        QuickRow::ResumePowerOn,
    ];

    pub const PLAY: [QuickRow; 10] = [
        QuickRow::Resume,
        QuickRow::UndoSave,
        QuickRow::UndoLoad,
        QuickRow::UndoReset,
        QuickRow::States,
        QuickRow::Screenshots,
        QuickRow::Cheats,
        QuickRow::Guide,
        QuickRow::Settings,
        QuickRow::ExitGame,
    ];

    pub const CHEAT_LIST: [QuickRow; 1] = [QuickRow::CheatList];

    pub const SETTINGS: [QuickRow; 3] = [
        QuickRow::PlayScreen,
        QuickRow::PlayGameplay,
        QuickRow::PlayControls,
    ];

    pub const PLAY_SCREEN: [QuickRow; 14] = [
        QuickRow::Shader,
        QuickRow::Model,
        QuickRow::Overlay,
        QuickRow::Bezel,
        QuickRow::Reflection,
        QuickRow::Scale,
        QuickRow::Stretch,
        QuickRow::Palette,
        QuickRow::ColourCorrection,
        QuickRow::Blending,
        QuickRow::PlayBrightness,
        QuickRow::PlayBlueLight,
        QuickRow::PlaySaturation,
        QuickRow::PlayContrast,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn page(self) -> &'static [QuickRow] {
        match self {
            QuickRow::ScreenGeneral
            | QuickRow::ScreenGba
            | QuickRow::ScreenGbc
            | QuickRow::ScreenGb => &QuickRow::SCREEN,
            QuickRow::Brightness
            | QuickRow::BlueLight
            | QuickRow::Saturation
            | QuickRow::Contrast
            | QuickRow::RefreshRate => &QuickRow::SCREEN_GENERAL,
            QuickRow::PlayBrightness
            | QuickRow::PlayBlueLight
            | QuickRow::PlaySaturation
            | QuickRow::PlayContrast => &QuickRow::PLAY_SCREEN,
            QuickRow::GbaShader
            | QuickRow::GbaOverlay
            | QuickRow::GbaColourCorrection
            | QuickRow::GbaBlending
            | QuickRow::GbaBezel
            | QuickRow::GbaReflection
            | QuickRow::GbaScale => &QuickRow::SCREEN_GBA,
            QuickRow::GbcShader
            | QuickRow::GbcOverlay
            | QuickRow::GbcColourCorrection
            | QuickRow::GbcBlending
            | QuickRow::GbcBezel
            | QuickRow::GbcReflection
            | QuickRow::GbcScale
            | QuickRow::GbcStretch => &QuickRow::SCREEN_GBC,
            QuickRow::GbShader
            | QuickRow::GbModel
            | QuickRow::GbOverlay
            | QuickRow::GbColourCorrection
            | QuickRow::GbBlending
            | QuickRow::GbPalette
            | QuickRow::GbBezel
            | QuickRow::GbReflection
            | QuickRow::GbScale
            | QuickRow::GbStretch => &QuickRow::SCREEN_GB,
            QuickRow::FastForward
            | QuickRow::FastForwardSound
            | QuickRow::Rewind
            | QuickRow::Rumble
            | QuickRow::LeftStick
            | QuickRow::ResumeInsert
            | QuickRow::ResumePowerOn => &QuickRow::GAME,
            QuickRow::Wallpaper
            | QuickRow::WallpaperTint
            | QuickRow::Theme
            | QuickRow::Recents
            | QuickRow::ShelfMode
            | QuickRow::ShowTitles
            | QuickRow::KidMode
            | QuickRow::KidShelf => &QuickRow::GENERAL,
            QuickRow::Wifi
            | QuickRow::DateTime
            | QuickRow::LidOff
            | QuickRow::BatteryDisplay
            | QuickRow::CheckUpdates
            | QuickRow::About
            | QuickRow::Nickname => &QuickRow::SYSTEM,
            QuickRow::WifiPower | QuickRow::Networks => &QuickRow::WIFI,
            QuickRow::FetchArt | QuickRow::Romm | QuickRow::Server => &QuickRow::NETWORK,
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => &QuickRow::NETWORK,
            QuickRow::RommProtocol
            | QuickRow::RommServer
            | QuickRow::RommPort
            | QuickRow::RommSelfSigned
            | QuickRow::RommPair
            | QuickRow::RommStatus
            | QuickRow::RommPairedServer
            | QuickRow::RommDisconnect => &QuickRow::ROMM,
            QuickRow::ControlsShelf
            | QuickRow::ControlsCollections
            | QuickRow::Shortcuts
            | QuickRow::ControlsInGame => &QuickRow::CONTROL_PAGES,
            QuickRow::Resume
            | QuickRow::UndoSave
            | QuickRow::UndoLoad
            | QuickRow::UndoReset
            | QuickRow::States
            | QuickRow::Screenshots
            | QuickRow::Cheats
            | QuickRow::Guide
            | QuickRow::Settings
            | QuickRow::ExitGame => &QuickRow::PLAY,
            QuickRow::CheatList => &QuickRow::CHEAT_LIST,
            QuickRow::PlayScreen | QuickRow::PlayGameplay | QuickRow::PlayControls => {
                &QuickRow::SETTINGS
            }
            r if r.game_button().is_some() => &QuickRow::CONTROLS,
            r if r.shortcut().is_some() => &QuickRow::SHORTCUTS,
            QuickRow::CollPrev | QuickRow::CollNext => &QuickRow::COLLECTION_KEYS,
            r if r.carousel_action().is_some() => &QuickRow::SHELF_KEYS,
            QuickRow::Shader
            | QuickRow::Model
            | QuickRow::ColourCorrection
            | QuickRow::Palette
            | QuickRow::Bezel
            | QuickRow::Overlay
            | QuickRow::Reflection
            | QuickRow::Scale
            | QuickRow::Stretch
            | QuickRow::Blending => &QuickRow::PLAY_SCREEN,
            _ => &QuickRow::MAIN,
        }
    }

    pub fn parent(self) -> Option<QuickRow> {
        match self.page()[0] {
            QuickRow::ScreenGeneral => Some(QuickRow::Screen),
            QuickRow::Brightness => Some(QuickRow::ScreenGeneral),
            QuickRow::GbaShader => Some(QuickRow::ScreenGba),
            QuickRow::GbcShader => Some(QuickRow::ScreenGbc),
            QuickRow::GbShader => Some(QuickRow::ScreenGb),
            QuickRow::FastForward => Some(QuickRow::Game),
            QuickRow::PlayScreen => Some(QuickRow::Settings),
            QuickRow::Shader => Some(QuickRow::PlayScreen),
            QuickRow::GameUp => Some(QuickRow::ControlsInGame),
            QuickRow::ScSave => Some(QuickRow::Shortcuts),
            QuickRow::Theme => Some(QuickRow::General),
            QuickRow::Wifi => Some(QuickRow::System),
            QuickRow::Server => Some(QuickRow::Network),
            QuickRow::RommProtocol => Some(QuickRow::Romm),
            QuickRow::WifiPower => Some(QuickRow::Wifi),
            QuickRow::ControlsShelf => Some(QuickRow::Controls),
            QuickRow::ShelfPrev => Some(QuickRow::ControlsShelf),
            QuickRow::CheatList => Some(QuickRow::Cheats),
            QuickRow::CollPrev => Some(QuickRow::ControlsCollections),
            QuickRow::ControlsCollections => Some(QuickRow::Controls),
            _ => None,
        }
    }

    pub fn parent_in_game(self) -> Option<QuickRow> {
        match self.parent() {
            Some(QuickRow::Game) => Some(QuickRow::PlayGameplay),
            Some(QuickRow::ControlsInGame) => Some(QuickRow::PlayControls),
            parent => parent,
        }
    }

    pub fn centred(self) -> bool {
        [
            &QuickRow::MAIN[..],
            &QuickRow::PLAY,
            &QuickRow::SETTINGS,
            &QuickRow::SCREEN,
            &QuickRow::NETWORK,
            &QuickRow::CONTROL_PAGES,
        ]
        .contains(&self.page())
    }

    pub fn child(self) -> Option<QuickRow> {
        match self {
            QuickRow::Screen => Some(QuickRow::SCREEN[0]),
            QuickRow::Game => Some(QuickRow::GAME[0]),
            QuickRow::Settings => Some(QuickRow::SETTINGS[0]),
            QuickRow::PlayScreen => Some(QuickRow::PLAY_SCREEN[0]),
            QuickRow::PlayGameplay => Some(QuickRow::GAME[0]),
            QuickRow::PlayControls => Some(QuickRow::CONTROLS[0]),
            QuickRow::Shortcuts => Some(QuickRow::SHORTCUTS[0]),
            QuickRow::General => Some(QuickRow::GENERAL[0]),
            QuickRow::System => Some(QuickRow::SYSTEM[0]),
            QuickRow::Network => Some(QuickRow::NETWORK[0]),
            QuickRow::Romm => Some(QuickRow::ROMM[0]),
            QuickRow::Wifi => Some(QuickRow::WIFI[0]),
            QuickRow::Controls => Some(QuickRow::CONTROL_PAGES[0]),
            QuickRow::ControlsShelf => Some(QuickRow::SHELF_KEYS[0]),
            QuickRow::ControlsCollections => Some(QuickRow::COLLECTION_KEYS[0]),
            QuickRow::ControlsInGame => Some(QuickRow::CONTROLS[0]),
            QuickRow::ScreenGeneral => Some(QuickRow::SCREEN_GENERAL[0]),
            QuickRow::ScreenGba => Some(QuickRow::SCREEN_GBA[0]),
            QuickRow::ScreenGbc => Some(QuickRow::SCREEN_GBC[0]),
            QuickRow::ScreenGb => Some(QuickRow::SCREEN_GB[0]),
            _ => None,
        }
    }

    pub fn shown(self, hidden: &[QuickRow]) -> Vec<QuickRow> {
        self.page()
            .iter()
            .copied()
            .filter(|r| !hidden.contains(r))
            .collect()
    }

    pub fn position(self, hidden: &[QuickRow]) -> usize {
        self.shown(hidden)
            .iter()
            .position(|r| *r == self)
            .unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        match self {
            QuickRow::FastForward => "Fast Forward",
            QuickRow::FastForwardSound => "Fast Forward Sound",
            QuickRow::Screen => "Screen",
            QuickRow::Rumble => "Rumble",
            QuickRow::LeftStick => "Left Stick as D-Pad",
            QuickRow::ScreenGeneral => "General",
            QuickRow::Brightness | QuickRow::PlayBrightness => "Brightness",
            QuickRow::BlueLight | QuickRow::PlayBlueLight => "Blue Light",
            QuickRow::Saturation | QuickRow::PlaySaturation => "Saturation",
            QuickRow::Contrast | QuickRow::PlayContrast => "Contrast",
            QuickRow::RefreshRate => "Refresh Rate",
            QuickRow::DateTime => "Date & Time",
            QuickRow::About => "About",
            QuickRow::GbaShader => "Shader",
            QuickRow::GbShader => "Shader",
            QuickRow::GbcShader => "Shader",
            QuickRow::GbaColourCorrection => "Color Correction",
            QuickRow::GbColourCorrection => "Color Correction",
            QuickRow::GbcColourCorrection => "Color Correction",
            QuickRow::Game => "Gameplay",
            QuickRow::ResumeInsert => "Resume on Insert",
            QuickRow::ResumePowerOn => "Resume on Power On",
            QuickRow::Rewind => "Rewind",
            QuickRow::GbPalette => "Palette",
            QuickRow::GbModel | QuickRow::Model => "Model",
            QuickRow::Theme => "Theme",
            QuickRow::Wallpaper => "Wallpaper",
            QuickRow::Recents => "Recents",
            QuickRow::ShelfMode => "Shelf Mode",
            QuickRow::ShowTitles => "Game Titles",
            QuickRow::WallpaperTint => "Wallpaper Tint",
            QuickRow::Resume => "Resume",
            QuickRow::UndoSave => "Undo Save",
            QuickRow::UndoLoad => "Undo Load",
            QuickRow::UndoReset => "Undo Reset",
            QuickRow::States => "States",
            QuickRow::Screenshots => "Screenshots",
            QuickRow::Guide => "Guide",
            QuickRow::Settings => "Settings",
            QuickRow::ExitGame => "Exit Game",
            QuickRow::General => "Shelf",
            QuickRow::System => "System",
            QuickRow::BatteryDisplay => "Battery Display",
            QuickRow::LidOff => "Lid Power Off",
            QuickRow::KidMode => "Kid Mode",
            QuickRow::KidShelf => "Kid Shelf",
            QuickRow::FetchArt => "Fetch Missing Art",
            #[cfg(feature = "nds")]
            QuickRow::FetchBoxArt => "Fetch Box Art",
            QuickRow::Network => "Tools",
            QuickRow::Wifi | QuickRow::WifiPower => "Wi-Fi",
            QuickRow::Networks => "Network",
            QuickRow::CheckUpdates => "Check for Updates",
            QuickRow::Server => "Gamebit",
            QuickRow::Nickname => "Nickname",
            QuickRow::Romm => "RomM",
            QuickRow::RommProtocol => "Protocol",
            QuickRow::RommServer | QuickRow::RommPairedServer => "Server",
            QuickRow::RommPort => "Port",
            QuickRow::RommSelfSigned => "Accept Self-Signed",
            QuickRow::RommPair => "Pair",
            QuickRow::RommStatus => "Status",
            QuickRow::RommDisconnect => "Disconnect",
            QuickRow::Controls => "Controls",
            QuickRow::ControlsShelf => "Shelf",
            QuickRow::ControlsCollections => "Collections",
            QuickRow::ControlsInGame => "In-Game",
            QuickRow::PlayControls => "Controls",
            QuickRow::Shortcuts => "Shortcuts",
            QuickRow::GameUp
            | QuickRow::GameDown
            | QuickRow::GameLeft
            | QuickRow::GameRight
            | QuickRow::GameA
            | QuickRow::GameB
            | QuickRow::GameSelect
            | QuickRow::GameStart
            | QuickRow::GameL
            | QuickRow::GameR
            | QuickRow::GameTurboA
            | QuickRow::GameTurboB => self.game_button().map_or("", GameButton::label),
            QuickRow::ScSave
            | QuickRow::ScLoad
            | QuickRow::ScScreenshot
            | QuickRow::ScBrightUp
            | QuickRow::ScBrightDown
            | QuickRow::ScBlueDown
            | QuickRow::ScBlueUp
            | QuickRow::ScColour
            | QuickRow::ScPaletteBack
            | QuickRow::ScPaletteNext
            | QuickRow::ScShaderNext
            | QuickRow::ScShaderBack
            | QuickRow::ScFastForward
            | QuickRow::ScFastForwardToggle
            | QuickRow::ScRewind
            | QuickRow::ScSunlightUp
            | QuickRow::ScSunlightDown
            | QuickRow::ScReset
            | QuickRow::ScGuide => self.shortcut().map_or("", Shortcut::label),
            QuickRow::ShelfPrev
            | QuickRow::ShelfNext
            | QuickRow::ShelfFavorite
            | QuickRow::ShelfForget
            | QuickRow::CollPrev
            | QuickRow::CollNext => self.carousel_action().map_or("", CarouselAction::label),
            QuickRow::PlayScreen => "Screen",
            QuickRow::PlayGameplay => "Gameplay",
            QuickRow::Shader => "Shader",
            QuickRow::ColourCorrection => "Color Correction",
            QuickRow::Palette => "Palette",
            QuickRow::ScreenGba => "Game Boy Advance",
            QuickRow::ScreenGbc => "Game Boy Color",
            QuickRow::ScreenGb => "Game Boy",
            QuickRow::GbBezel => "Bezel",
            QuickRow::GbcBezel => "Bezel",
            QuickRow::GbaScale | QuickRow::GbScale | QuickRow::GbcScale | QuickRow::Scale => {
                "Scale"
            }
            QuickRow::GbStretch | QuickRow::GbcStretch | QuickRow::Stretch => "Stretch",
            QuickRow::GbaBlending
            | QuickRow::GbcBlending
            | QuickRow::GbBlending
            | QuickRow::Blending => "Frame Blending",
            QuickRow::GbaBezel => "Bezel",
            QuickRow::Bezel => "Bezel",
            QuickRow::Cheats | QuickRow::CheatList => "Cheats",
            QuickRow::GbaOverlay
            | QuickRow::GbOverlay
            | QuickRow::GbcOverlay
            | QuickRow::Overlay => "Overlay",
            QuickRow::GbaReflection
            | QuickRow::GbReflection
            | QuickRow::GbcReflection
            | QuickRow::Reflection => "Reflection",
        }
    }

    pub fn read_only(self) -> bool {
        self == QuickRow::RefreshRate
    }

    pub fn opens(self) -> bool {
        #[cfg(feature = "nds")]
        if self == QuickRow::FetchBoxArt {
            return true;
        }
        matches!(
            self,
            QuickRow::DateTime
                | QuickRow::FetchArt
                | QuickRow::About
                | QuickRow::Screen
                | QuickRow::Game
                | QuickRow::Resume
                | QuickRow::UndoSave
                | QuickRow::UndoLoad
                | QuickRow::UndoReset
                | QuickRow::States
                | QuickRow::Screenshots
                | QuickRow::Cheats
                | QuickRow::Guide
                | QuickRow::Settings
                | QuickRow::ExitGame
                | QuickRow::PlayScreen
                | QuickRow::PlayGameplay
                | QuickRow::General
                | QuickRow::System
                | QuickRow::Controls
                | QuickRow::ControlsShelf
                | QuickRow::ControlsCollections
                | QuickRow::ControlsInGame
                | QuickRow::PlayControls
                | QuickRow::Shortcuts
                | QuickRow::ScreenGba
                | QuickRow::ScreenGbc
                | QuickRow::ScreenGb
                | QuickRow::ScreenGeneral
                | QuickRow::Network
                | QuickRow::Wifi
                | QuickRow::Networks
                | QuickRow::CheckUpdates
                | QuickRow::Server
                | QuickRow::Romm
                | QuickRow::Nickname
                | QuickRow::RommServer
                | QuickRow::RommPort
                | QuickRow::RommPair
                | QuickRow::RommDisconnect
        )
    }

    pub fn game_button(self) -> Option<GameButton> {
        Some(match self {
            QuickRow::GameUp => GameButton::Up,
            QuickRow::GameDown => GameButton::Down,
            QuickRow::GameLeft => GameButton::Left,
            QuickRow::GameRight => GameButton::Right,
            QuickRow::GameA => GameButton::A,
            QuickRow::GameB => GameButton::B,
            QuickRow::GameSelect => GameButton::Select,
            QuickRow::GameStart => GameButton::Start,
            QuickRow::GameL => GameButton::L,
            QuickRow::GameR => GameButton::R,
            QuickRow::GameTurboA => GameButton::TurboA,
            QuickRow::GameTurboB => GameButton::TurboB,
            _ => return None,
        })
    }

    pub fn shortcut(self) -> Option<Shortcut> {
        Some(match self {
            QuickRow::ScSave => Shortcut::SaveState,
            QuickRow::ScLoad => Shortcut::LoadState,
            QuickRow::ScScreenshot => Shortcut::Screenshot,
            QuickRow::ScBrightUp => Shortcut::BrightnessUp,
            QuickRow::ScBrightDown => Shortcut::BrightnessDown,
            QuickRow::ScBlueDown => Shortcut::BlueLightDown,
            QuickRow::ScBlueUp => Shortcut::BlueLightUp,
            QuickRow::ScColour => Shortcut::ColorCorrection,
            QuickRow::ScPaletteBack => Shortcut::PaletteBack,
            QuickRow::ScPaletteNext => Shortcut::PaletteNext,
            QuickRow::ScShaderNext => Shortcut::ShaderNext,
            QuickRow::ScShaderBack => Shortcut::ShaderBack,
            QuickRow::ScFastForward => Shortcut::FastForward,
            QuickRow::ScFastForwardToggle => Shortcut::FastForwardToggle,
            QuickRow::ScRewind => Shortcut::Rewind,
            QuickRow::ScSunlightUp => Shortcut::SunlightUp,
            QuickRow::ScSunlightDown => Shortcut::SunlightDown,
            QuickRow::ScReset => Shortcut::Reset,
            QuickRow::ScGuide => Shortcut::Guide,
            _ => return None,
        })
    }

    pub fn carousel_action(self) -> Option<CarouselAction> {
        Some(match self {
            QuickRow::ShelfPrev => CarouselAction::PreviousShelf,
            QuickRow::ShelfNext => CarouselAction::NextShelf,
            QuickRow::ShelfFavorite => CarouselAction::Favorite,
            QuickRow::ShelfForget => CarouselAction::ForgetRecent,
            QuickRow::CollPrev => CarouselAction::PreviousCollection,
            QuickRow::CollNext => CarouselAction::NextCollection,
            _ => return None,
        })
    }

    pub fn binds(self) -> bool {
        self.game_button().is_some()
            || self.shortcut().is_some()
            || self.carousel_action().is_some()
    }

    pub fn up(self, hidden: &[QuickRow]) -> QuickRow {
        let rows = self.shown(hidden);
        rows[(self.position(hidden) + rows.len() - 1) % rows.len()]
    }

    pub fn down(self, hidden: &[QuickRow]) -> QuickRow {
        let rows = self.shown(hidden);
        rows[(self.position(hidden) + 1) % rows.len()]
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum QuickValue {
    Speed1_5,
    Speed2,
    Speed3,
    Speed4,
    Speed6,
    On,
    Off,
    Lcd3x,
    Grid,
    Dot,
    Simpletex,
    Shimmerless,
    Authentic,
    GameBoy,
    Pocket,
    Dark,
    Light,
    Show,
    Hide,
    Low,
    Medium,
    High,
    Min1,
    Min3,
    Min5,
    Min10,
    Min15,
    Min30,
    Level0,
    Level1,
    Level2,
    Level3,
    Level4,
    Level5,
    Level6,
    Level7,
    Level8,
    Level9,
    Level10,
    Level11,
    Level12,
    Level13,
    Level14,
    Level15,
    SpFrame,
    Integer,
    Fit,
    Classic,
    FullScreen,
    Mix,
    Ghosting,
    Https,
    Http,
    All,
    Collections,
    OneShelf,
    Shelves,
    Both,
    Icon,
    Percentage,
    Hz60,
    Hz120,
}

impl QuickValue {
    pub const ALL: [QuickValue; 62] = [
        QuickValue::Speed1_5,
        QuickValue::Speed2,
        QuickValue::Speed3,
        QuickValue::Speed4,
        QuickValue::Speed6,
        QuickValue::On,
        QuickValue::Off,
        QuickValue::Lcd3x,
        QuickValue::Grid,
        QuickValue::Dot,
        QuickValue::Simpletex,
        QuickValue::Shimmerless,
        QuickValue::Authentic,
        QuickValue::GameBoy,
        QuickValue::Pocket,
        QuickValue::Dark,
        QuickValue::Light,
        QuickValue::Show,
        QuickValue::Hide,
        QuickValue::Low,
        QuickValue::Medium,
        QuickValue::High,
        QuickValue::Min1,
        QuickValue::Min3,
        QuickValue::Min5,
        QuickValue::Min10,
        QuickValue::Min15,
        QuickValue::Min30,
        QuickValue::Level0,
        QuickValue::Level1,
        QuickValue::Level2,
        QuickValue::Level3,
        QuickValue::Level4,
        QuickValue::Level5,
        QuickValue::Level6,
        QuickValue::Level7,
        QuickValue::Level8,
        QuickValue::Level9,
        QuickValue::Level10,
        QuickValue::Level11,
        QuickValue::Level12,
        QuickValue::Level13,
        QuickValue::Level14,
        QuickValue::Level15,
        QuickValue::SpFrame,
        QuickValue::Integer,
        QuickValue::Fit,
        QuickValue::Classic,
        QuickValue::FullScreen,
        QuickValue::Mix,
        QuickValue::Ghosting,
        QuickValue::Https,
        QuickValue::Http,
        QuickValue::All,
        QuickValue::Collections,
        QuickValue::OneShelf,
        QuickValue::Shelves,
        QuickValue::Both,
        QuickValue::Icon,
        QuickValue::Percentage,
        QuickValue::Hz60,
        QuickValue::Hz120,
    ];

    pub const LEVELS: [QuickValue; 16] = [
        QuickValue::Level0,
        QuickValue::Level1,
        QuickValue::Level2,
        QuickValue::Level3,
        QuickValue::Level4,
        QuickValue::Level5,
        QuickValue::Level6,
        QuickValue::Level7,
        QuickValue::Level8,
        QuickValue::Level9,
        QuickValue::Level10,
        QuickValue::Level11,
        QuickValue::Level12,
        QuickValue::Level13,
        QuickValue::Level14,
        QuickValue::Level15,
    ];

    pub const LID_OFF: [QuickValue; 6] = [
        QuickValue::Min1,
        QuickValue::Min3,
        QuickValue::Min5,
        QuickValue::Min10,
        QuickValue::Min15,
        QuickValue::Min30,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn text(self) -> &'static str {
        match self {
            QuickValue::Speed1_5 => "1.5×",
            QuickValue::Speed2 => "2×",
            QuickValue::Speed3 => "3×",
            QuickValue::Speed4 => "4×",
            QuickValue::Speed6 => "6×",
            QuickValue::On => "On",
            QuickValue::Off => "Off",
            QuickValue::Lcd3x => "LCD",
            QuickValue::Grid => "Grid",
            QuickValue::Dot => "Dot",
            QuickValue::Simpletex => "Simpletex",
            QuickValue::Shimmerless => "Shimmerless",
            QuickValue::Authentic => "Authentic",
            QuickValue::GameBoy => "Game Boy",
            QuickValue::Pocket => "Pocket",
            QuickValue::Dark => "Dark",
            QuickValue::Light => "Light",
            QuickValue::Show => "Show",
            QuickValue::Hide => "Hide",
            QuickValue::All => "All",
            QuickValue::Collections => "Collections",
            QuickValue::OneShelf => "One Shelf",
            QuickValue::Shelves => "Shelves",
            QuickValue::Both => "Both",
            QuickValue::Icon => "Icon",
            QuickValue::Percentage => "Percentage",
            QuickValue::Low => "25%",
            QuickValue::Medium => "45%",
            QuickValue::High => "65%",
            QuickValue::Min1 => "1 min",
            QuickValue::Min3 => "3 min",
            QuickValue::Min5 => "5 min",
            QuickValue::Min10 => "10 min",
            QuickValue::Min15 => "15 min",
            QuickValue::Min30 => "30 min",
            QuickValue::Level0 => "0",
            QuickValue::Level1 => "1",
            QuickValue::Level2 => "2",
            QuickValue::Level3 => "3",
            QuickValue::Level4 => "4",
            QuickValue::Level5 => "5",
            QuickValue::Level6 => "6",
            QuickValue::Level7 => "7",
            QuickValue::Level8 => "8",
            QuickValue::Level9 => "9",
            QuickValue::Level10 => "10",
            QuickValue::Level11 => "11",
            QuickValue::Level12 => "12",
            QuickValue::Level13 => "13",
            QuickValue::Level14 => "14",
            QuickValue::Level15 => "15",
            QuickValue::SpFrame => "SP Screen",
            QuickValue::Integer => "Integer",
            QuickValue::Fit => "Fit",
            QuickValue::Classic => "Classic",
            QuickValue::FullScreen => "Full Screen",
            QuickValue::Mix => "Mix",
            QuickValue::Ghosting => "Ghosting",
            QuickValue::Https => "HTTPS",
            QuickValue::Http => "HTTP",
            QuickValue::Hz60 => "60 Hz",
            QuickValue::Hz120 => "120 Hz",
        }
    }

    pub fn level(n: u8) -> QuickValue {
        QuickValue::LEVELS[usize::from(n).min(QuickValue::LEVELS.len() - 1)]
    }

    pub fn speed(quarters: u8) -> Option<QuickValue> {
        match quarters {
            0 => Some(QuickValue::Off),
            6 => Some(QuickValue::Speed1_5),
            8 => Some(QuickValue::Speed2),
            12 => Some(QuickValue::Speed3),
            16 => Some(QuickValue::Speed4),
            24 => Some(QuickValue::Speed6),
            _ => None,
        }
    }

    pub fn minutes(self) -> Option<u8> {
        Some(match self {
            QuickValue::Min1 => 1,
            QuickValue::Min3 => 3,
            QuickValue::Min5 => 5,
            QuickValue::Min10 => 10,
            QuickValue::Min15 => 15,
            QuickValue::Min30 => 30,
            _ => return None,
        })
    }

    pub fn flag(on: bool) -> QuickValue {
        if on {
            QuickValue::On
        } else {
            QuickValue::Off
        }
    }
}

pub const QUICK_PITCH: f32 = 52.0;
pub const QUICK_EDGE: f32 = 32.0;
pub const QUICK_LABEL_X: f32 = 53.0;
pub const QUICK_VALUE_GAP: f32 = 24.0;
pub(crate) const VALUE_MIN_SCALE: f32 = 0.6;
pub(crate) const POINTER_GAP: f32 = 17.0;
const POINTER_SCALE: usize = 3;
const POINTER: [&str; 11] = [
    "X.....", "XX....", "XoX...", "XooX..", "XoooX.", "XooooX", "XoooX.", "XooX..", "XoX...",
    "XX....", "X.....",
];
pub(crate) const POINTER_BLEED: u32 = 4;
const GROUND_SCRIM: f32 = 0.65;
const GAME_SCRIM: f32 = 0.8;
pub(crate) const TYPE_DROP: f32 = 4.0;
pub(crate) const LEGEND_Y: f32 = 427.0;
pub(crate) const DIM_INK: [u8; 3] = [0x9a, 0x9a, 0xa4];
const DESCRIPTION_PX: f32 = 16.0;
const DESCRIPTION_GAP: f32 = 8.0;
const PANEL_GAP: f32 = 12.0;
const WARNING_PX: f32 = 22.0;
const WARNING_GAP: u32 = 10;

pub fn quick_label_face(row: QuickRow, lit: bool) -> UndoFace {
    quick_text_face(row.label(), if lit { MENU_INK } else { DIM_INK })
}

fn cap_centre(label: &fontdue::Font, h: u32) -> f32 {
    match label.horizontal_line_metrics(MENU_PX) {
        Some(v) => {
            (h as f32 - v.new_line_size) / 2.0 + v.ascent
                - label.metrics('H', MENU_PX).height as f32 / 2.0
        }
        None => h as f32 / 2.0,
    }
}

pub fn quick_pointer_face() -> UndoFace {
    let s = POINTER_SCALE;
    let w = POINTER[0].len() * s;
    let h = (MENU_H + 2 * POINTER_BLEED) as usize;
    let centre = match text::label_font() {
        Some(label) => cap_centre(label, MENU_H),
        None => MENU_H as f32 / 2.0,
    } + POINTER_BLEED as f32;
    let tip = POINTER.len() / 2 * s + s / 2;
    let top = (centre - tip as f32).round() as usize;
    let mut rgba = vec![0u8; w * h * 4];
    for (y, row) in POINTER.iter().enumerate() {
        for (x, _) in row.chars().enumerate().filter(|(_, ch)| *ch != '.') {
            for py in top + y * s..top + (y + 1) * s {
                for px in x * s..(x + 1) * s {
                    let at = (py * w + px) * 4;
                    rgba[at..at + 4].copy_from_slice(&[
                        MENU_INK[0],
                        MENU_INK[1],
                        MENU_INK[2],
                        0xff,
                    ]);
                }
            }
        }
    }
    UndoFace {
        rgba,
        w: w as u32,
        h: h as u32,
    }
}

pub fn quick_value_face(text: &str, lit: bool) -> UndoFace {
    quick_text_face(text, if lit { MENU_INK } else { DIM_INK })
}

const FAINT_INK: [u8; 3] = [0x6c, 0x6c, 0x76];

pub fn quick_placeholder_face(text: &str, lit: bool) -> UndoFace {
    quick_text_face(text, if lit { DIM_INK } else { FAINT_INK })
}

pub fn quick_warning_value_face(text: &str, lit: bool) -> UndoFace {
    let words = quick_value_face(text, lit);
    let (Some((cov, iw, ih)), Some(label)) = (
        crate::icon::icon_coverage(Icon::Alert, WARNING_PX),
        text::label_font(),
    ) else {
        return words;
    };
    let (w, h) = (iw + WARNING_GAP + words.w, words.h);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let top = (cap_centre(label, h) - ih as f32 / 2.0).round().max(0.0) as u32;
    blit(
        &mut rgba,
        w,
        &words.rgba,
        words.w,
        words.h,
        iw + WARNING_GAP,
        0,
    );
    for gy in 0..ih.min(h.saturating_sub(top)) {
        for gx in 0..iw {
            let a = cov[(gy * iw + gx) as usize];
            if a == 0 {
                continue;
            }
            let at = (((top + gy) * w + MENU_PAD + gx) * 4) as usize;
            rgba[at..at + 4].copy_from_slice(&[WARNING_INK[0], WARNING_INK[1], WARNING_INK[2], a]);
        }
    }
    UndoFace { rgba, w, h }
}

pub(crate) fn quick_text_face(label: &str, colour: [u8; 3]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let layout = text::fit(font, label, OUT_W as f32, 1, MENU_PX, MENU_PX);
    let set = layout
        .lines
        .iter()
        .map(|l| text::line_width(font, l, layout.px, layout.tracking))
        .fold(0.0, f32::max);
    let w = set.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, colour);
    UndoFace { rgba, w, h: MENU_H }
}

pub fn quick_legend_faces(ink: [u8; 3]) -> [UndoFace; 8] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), "Back", hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            "Change",
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), "Open", hint, false),
        with_hint(button_face(ButtonLegend::B), "Resume", hint, true),
        with_hint(button_face(ButtonLegend::X), "Restart", hint, false),
        with_hint(button_face(ButtonLegend::A), "Set", hint, false),
        with_hint(button_face(ButtonLegend::X), "Clear", hint, false),
        with_hint(button_face(ButtonLegend::Y), "Reset All", hint, true),
    ]
}

pub fn picking_legend_faces(ink: [u8; 3]) -> [UndoFace; 8] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), "Cancel", hint, true),
        with_hint(button_face(ButtonLegend::A), "Select", hint, false),
        with_hint(button_face(ButtonLegend::A), "Unselect", hint, false),
        with_hint(button_face(ButtonLegend::B), "Back", hint, true),
        with_hint(button_face(ButtonLegend::A), "Add", hint, false),
        with_hint(button_face(ButtonLegend::B), "Keep", hint, true),
        with_hint(button_face(ButtonLegend::A), "Remove", hint, false),
        with_hint(button_face(ButtonLegend::A), "Drop", hint, false),
    ]
}

pub fn add_legend(ink: [u8; 3], n: usize) -> UndoFace {
    with_hint(
        button_face(ButtonLegend::Start),
        &format!("Add {n}"),
        Some(ink),
        false,
    )
}

pub fn quick_description_face(lines: &[&str]) -> UndoFace {
    let Some(font) = text::label_font() else {
        return UndoFace {
            rgba: Vec::new(),
            w: 0,
            h: 0,
        };
    };
    let line_h = (DESCRIPTION_PX * 1.4).ceil() as u32;
    let faces: Vec<(Vec<u8>, u32)> = lines
        .iter()
        .map(|line| {
            let layout = text::fit(font, line, OUT_W as f32, 1, DESCRIPTION_PX, DESCRIPTION_PX);
            let w = text::line_width(font, &layout.lines[0], layout.px, layout.tracking).ceil()
                as u32
                + 2;
            let mut rgba = vec![0u8; (w * line_h * 4) as usize];
            text::draw_centred(&mut rgba, w, line_h, &layout, DIM_INK);
            (rgba, w)
        })
        .collect();
    let w = faces.iter().map(|(_, w)| *w).max().unwrap_or(0);
    let h = line_h * faces.len() as u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for (i, (face, fw)) in faces.iter().enumerate() {
        crate::plate::blit(
            &mut rgba,
            w,
            face,
            *fw,
            line_h,
            (w - fw) / 2,
            i as u32 * line_h,
        );
    }
    UndoFace { rgba, w, h }
}

/// Cancel, Swap, Choose. Swap keeps the button before the word, the way the old arrows did.
pub fn core_button_legends(ink: [u8; 3]) -> Vec<UndoFace> {
    let hint = Some(ink);
    vec![
        with_hint(button_face(ButtonLegend::B), "Cancel", hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            "Swap",
            hint,
            true,
        ),
        with_hint(button_face(ButtonLegend::A), "Choose", hint, false),
    ]
}

/// Cancel, Mode, Swap, Link, OK, Back, End Link.
pub fn link_button_legends(ink: [u8; 3]) -> Vec<UndoFace> {
    let hint = Some(ink);
    vec![
        with_hint(button_face(ButtonLegend::B), "Cancel", hint, true),
        with_hint(button_face(ButtonLegend::Select), "Mode", hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            "Swap",
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), "Link", hint, false),
        with_hint(button_face(ButtonLegend::A), "OK", hint, false),
        with_hint(button_face(ButtonLegend::B), "Back", hint, true),
        with_hint(button_face(ButtonLegend::A), "End Link", hint, false),
    ]
}

pub fn clock_legend_faces(ink: [u8; 3]) -> [UndoFace; 6] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::A), "Done", hint, false),
        with_hint(up_down_pair(), "Change", hint, false),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            "Page",
            hint,
            false,
        ),
        with_hint(button_face(ButtonLegend::A), "Change", hint, false),
        with_hint(button_face(ButtonLegend::A), "Select", hint, false),
        with_hint(button_face(ButtonLegend::B), "Done", hint, true),
    ]
}

pub fn repair_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    prompt_legends(ink, "Not now", "Repair")
}

pub fn update_legends(ink: [u8; 3]) -> [UndoFace; 3] {
    let [cancel, install] = prompt_legends(ink, "Cancel", "Install");
    [
        cancel,
        install,
        with_hint(button_face(ButtonLegend::B), "Back", Some(ink), true),
    ]
}

pub fn delete_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), "Keep", hint, true),
        with_hint(button_face(ButtonLegend::X), "Delete", hint, false),
    ]
}

pub fn fetch_choice_legends(ink: [u8; 3]) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), "Cancel", hint, true),
        with_hint(
            button_pair(ButtonLegend::Left, ButtonLegend::Right),
            "Pick",
            hint,
            false,
        ),
    ]
}

pub fn fetch_legends(ink: [u8; 3]) -> UndoFace {
    with_hint(button_face(ButtonLegend::B), "Stop", Some(ink), true)
}

fn small_button(which: ButtonLegend) -> UndoFace {
    let (src, w, h) = button_legend(which);
    let side = PRINT_STOP_BUTTON;
    let rgba = crate::art::cover_rgba(src, w, h, side, side).unwrap_or_default();
    UndoFace {
        rgba,
        w: side,
        h: side,
    }
}

pub fn print_stop_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(small_button(ButtonLegend::B), "Stop", Some(ink), true)
}

pub fn small_prompt_legends(ink: [u8; 3], no: &str, yes: &str) -> [UndoFace; 2] {
    [
        with_hint(small_button(ButtonLegend::B), no, Some(ink), true),
        with_hint(small_button(ButtonLegend::A), yes, Some(ink), true),
    ]
}

pub fn fetch_skip_legend(ink: [u8; 3]) -> UndoFace {
    with_hint(button_face(ButtonLegend::X), "Skip", Some(ink), false)
}

const PRINT_STOP_BUTTON: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudioGlyph {
    A,
    B,
    X,
    Y,
    LeftRight,
    UpDown,
}

pub fn studio_legend(
    glyph: StudioGlyph,
    word: &str,
    ink: [u8; 3],
    hint_on_right: bool,
) -> UndoFace {
    let button = match glyph {
        StudioGlyph::A => button_face(ButtonLegend::A),
        StudioGlyph::B => button_face(ButtonLegend::B),
        StudioGlyph::X => button_face(ButtonLegend::X),
        StudioGlyph::Y => button_face(ButtonLegend::Y),
        StudioGlyph::LeftRight => button_pair(ButtonLegend::Left, ButtonLegend::Right),
        StudioGlyph::UpDown => up_down_pair(),
    };
    with_hint(button, word, Some(ink), hint_on_right)
}

pub fn prompt_legends(ink: [u8; 3], no: &str, yes: &str) -> [UndoFace; 2] {
    let hint = Some(ink);
    [
        with_hint(button_face(ButtonLegend::B), no, hint, true),
        with_hint(button_face(ButtonLegend::A), yes, hint, false),
    ]
}

/// `hint_on_right` puts the word after the button, for a legend parked on the left of the footer.
fn with_hint(button: UndoFace, label: &str, ink: Option<[u8; 3]>, hint_on_right: bool) -> UndoFace {
    let word = match ink {
        Some(ink) => word_ink(label, ink),
        None => word_face(label),
    };
    let w = button.w + CAP_GAP + word.w + HINT_EDGE;
    let h = button.h;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let text_y = h.saturating_sub(word.h) / 2;
    let (button_x, text_x) = match hint_on_right {
        true => (0, button.w + CAP_GAP),
        false => (word.w + CAP_GAP, 0),
    };
    blit(&mut rgba, w, &button.rgba, button.w, button.h, button_x, 0);
    blit(&mut rgba, w, &word.rgba, word.w, word.h, text_x, text_y);
    UndoFace { rgba, w, h }
}

pub(crate) fn button_face(which: ButtonLegend) -> UndoFace {
    let (rgba, w, h) = button_legend(which);
    UndoFace {
        rgba: rgba.to_vec(),
        w,
        h,
    }
}

const ARROW_EDGE: u32 = 480;

pub(crate) fn up_down_pair() -> UndoFace {
    let (left, lw, lh) = button_legend(ButtonLegend::Left);
    let (right, rw, rh) = button_legend(ButtonLegend::Right);
    join(
        (&arrow_turned(left, lw, lh), lw, lh),
        (&arrow_turned(right, rw, rh), rw, rh),
    )
}

fn arrow_turned(px: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w as usize, h as usize);
    let margin = h / 5;
    let ink = |x: usize, y: usize| {
        let at = (y * w + x) * 4;
        match px[at + 3] {
            255 => px[at..at + 3].iter().map(|&c| c as u32).sum::<u32>(),
            _ => u32::MAX,
        }
    };
    let seed = (margin..h - margin)
        .flat_map(|y| (margin..w - margin).map(move |x| (x, y)))
        .min_by_key(|&(x, y)| ink(x, y));
    let mut arrow = Vec::new();
    let mut seen = vec![false; w * h];
    let mut todo: Vec<(usize, usize)> = seed.into_iter().collect();
    while let Some((x, y)) = todo.pop() {
        if x >= w || y >= h || seen[y * w + x] || ink(x, y) > ARROW_EDGE {
            continue;
        }
        seen[y * w + x] = true;
        arrow.push((x, y));
        todo.extend([
            (x + 1, y),
            (x.wrapping_sub(1), y),
            (x, y + 1),
            (x, y.wrapping_sub(1)),
        ]);
    }
    let mut out = px.to_vec();
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (
        arrow.iter().map(|p| p.0).min(),
        arrow.iter().map(|p| p.0).max(),
        arrow.iter().map(|p| p.1).min(),
        arrow.iter().map(|p| p.1).max(),
    ) else {
        return out;
    };
    let side = (x1 - x0).max(y1 - y0) + 3;
    let (left, top) = ((x0 + x1 - side) / 2, (y0 + y1 - side) / 2);
    for y in 0..side {
        for x in 0..side {
            let from = ((top + side - 1 - x) * w + left + y) * 4;
            let to = ((top + y) * w + left + x) * 4;
            out[to..to + 4].copy_from_slice(&px[from..from + 4]);
        }
    }
    out
}

pub(crate) fn button_pair(left: ButtonLegend, right: ButtonLegend) -> UndoFace {
    let (a, aw, ah) = button_legend(left);
    let (b, bw, bh) = button_legend(right);
    join((a, aw, ah), (b, bw, bh))
}

fn join((a, aw, ah): (&[u8], u32, u32), (b, bw, bh): (&[u8], u32, u32)) -> UndoFace {
    let opaque =
        |px: &[u8], w: u32, h: u32, x: u32| px[(((h / 2) * w + x) * 4 + 3) as usize] == 255;
    let keep_a = (0..aw)
        .rev()
        .find(|&x| opaque(a, aw, ah, x))
        .map_or(aw, |x| x + 1);
    let skip_b = (0..bw).find(|&x| opaque(b, bw, bh, x)).unwrap_or(0);
    let (w, h) = (keep_a + bw - skip_b, ah.max(bh));
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let row = (y * w * 4) as usize;
        if y < ah {
            let from = (y * aw * 4) as usize;
            rgba[row..row + (keep_a * 4) as usize]
                .copy_from_slice(&a[from..from + (keep_a * 4) as usize]);
        }
        if y < bh {
            let from = ((y * bw + skip_b) * 4) as usize;
            let to = row + (keep_a * 4) as usize;
            let n = ((bw - skip_b) * 4) as usize;
            rgba[to..to + n].copy_from_slice(&b[from..from + n]);
        }
    }
    UndoFace { rgba, w, h }
}

pub type FacePair = [(TexId, u32, u32); 2];

pub struct QuickMenuFaces {
    pub labels: Vec<[(TexId, u32, u32); 2]>,
    pub pointer: (TexId, u32, u32),
    pub values: Vec<[(TexId, u32, u32); 2]>,
    pub legend: [(TexId, u32); 8],
    pub legend_light: [(TexId, u32); 8],
    pub descriptions: [(TexId, u32, u32); 2],
}

pub struct QuickMenu<'a> {
    pub row: QuickRow,
    pub hidden: &'a [QuickRow],
    pub values: [Option<QuickValue>; QuickRow::ALL.len()],
    pub clock: Option<[(TexId, u32, u32); 2]>,
    pub wallpaper: Option<[(TexId, u32, u32); 2]>,
    pub networks: Option<[(TexId, u32, u32); 2]>,
    pub romm: [Option<[(TexId, u32, u32); 2]>; 4],
    pub kid_shelf: Option<[(TexId, u32, u32); 2]>,
    pub nickname: Option<[(TexId, u32, u32); 2]>,
    pub faces: Option<&'a QuickMenuFaces>,
    pub ground: Option<MenuGround>,
    pub palette: Option<[(TexId, u32, u32); 2]>,
    pub gba_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gb_bezel: Option<[(TexId, u32, u32); 2]>,
    pub gbc_bezel: Option<[(TexId, u32, u32); 2]>,
    pub bezel: Option<[(TexId, u32, u32); 2]>,
    pub gba_overlay: Option<[(TexId, u32, u32); 2]>,
    pub gb_overlay: Option<[(TexId, u32, u32); 2]>,
    pub gbc_overlay: Option<[(TexId, u32, u32); 2]>,
    pub overlay: Option<[(TexId, u32, u32); 2]>,
    pub bound: Option<&'a [Option<FacePair>]>,
    pub description: Option<(TexId, u32, u32)>,
    pub over_game: bool,
    /// Where the sliding footer starts. The scrim stops there so it does not darken the strip.
    pub footer_top: f32,
    pub canvas: Canvas,
}

impl QuickMenu<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        match (self.over_game, self.row.page() == QuickRow::PLAY_SCREEN) {
            (false, _) => draw_menu_ground(self.canvas, self.ground, out),
            (true, panel) => {
                let y = match panel {
                    true => quick_row_top(self.canvas, self.row.page()[0], self.hidden) - PANEL_GAP,
                    false => 0.0,
                };
                let bottom = self.footer_top.max(y);
                out.push(Draw::Rect {
                    x: 0.0,
                    y,
                    w: self.canvas.w,
                    h: bottom - y,
                    colour: [0.0, 0.0, 0.0, GAME_SCRIM],
                });
            }
        }
        let Some(faces) = self.faces else {
            return;
        };
        let (right, pad) = (self.canvas.w - QUICK_EDGE, MENU_PAD as f32);
        let main_w = self
            .row
            .page()
            .iter()
            .filter(|r| !self.hidden.contains(r))
            .filter_map(|r| faces.labels.get(r.index()))
            .map(|l| l[1].1)
            .max()
            .unwrap_or(0);
        let shown = self.row.shown(self.hidden);
        let (start, len) = quick_window(self.canvas, self.row, self.hidden);
        for row in shown.into_iter().skip(start).take(len) {
            let y = quick_row_top_at(self.canvas, row, self.row, self.hidden) + TYPE_DROP;
            let lit = row == self.row;
            let mut label_end = QUICK_LABEL_X;
            if let Some(&label) = faces.labels.get(row.index()).map(|l| &l[lit as usize]) {
                let x = match row.centred() {
                    true => self.canvas.centred(main_w as f32),
                    false => QUICK_LABEL_X - pad,
                };
                label_end = x + label.1 as f32 - pad;
                push_label(out, faces, label, x, y, lit);
            }
            let value = match row {
                QuickRow::DateTime => self.clock.map(|c| c[lit as usize]),
                QuickRow::Wallpaper => self.wallpaper.map(|c| c[lit as usize]),
                QuickRow::Wifi | QuickRow::Networks => self.networks.map(|c| c[lit as usize]),
                QuickRow::Romm => self.romm[0].map(|c| c[lit as usize]),
                QuickRow::RommServer | QuickRow::RommPairedServer => {
                    self.romm[1].map(|c| c[lit as usize])
                }
                QuickRow::RommPort => self.romm[2].map(|c| c[lit as usize]),
                QuickRow::RommStatus => self.romm[3].map(|c| c[lit as usize]),
                QuickRow::KidShelf => self.kid_shelf.map(|c| c[lit as usize]),
                QuickRow::Nickname => self.nickname.map(|c| c[lit as usize]),
                QuickRow::Palette | QuickRow::GbPalette => self.palette.map(|c| c[lit as usize]),
                QuickRow::GbaBezel => self.gba_bezel.map(|c| c[lit as usize]),
                QuickRow::GbBezel => self.gb_bezel.map(|c| c[lit as usize]),
                QuickRow::GbcBezel => self.gbc_bezel.map(|c| c[lit as usize]),
                QuickRow::Bezel => self.bezel.map(|c| c[lit as usize]),
                QuickRow::GbaOverlay => self.gba_overlay.map(|c| c[lit as usize]),
                QuickRow::GbOverlay => self.gb_overlay.map(|c| c[lit as usize]),
                QuickRow::GbcOverlay => self.gbc_overlay.map(|c| c[lit as usize]),
                QuickRow::Overlay => self.overlay.map(|c| c[lit as usize]),
                _ if row.binds() => self
                    .bound
                    .and_then(|b| b.get(row.index()).copied().flatten())
                    .map(|c| c[lit as usize]),
                _ => self.values[row.index()]
                    .and_then(|v| faces.values.get(v.index()))
                    .map(|v| v[lit as usize]),
            };
            let Some((tex, w, h)) = value else {
                continue;
            };
            let room = right - label_end - QUICK_VALUE_GAP;
            let s = (room / (w as f32 - 2.0 * pad)).clamp(VALUE_MIN_SCALE, 1.0);
            let (sw, sh) = (w as f32 * s, h as f32 * s);
            out.push(Draw::Tex {
                x: (right - (w as f32 - pad) * s).round(),
                y: (y + (h as f32 - sh) / 2.0).round(),
                w: sw,
                h: sh,
                tex,
                alpha: 1.0,
            });
        }
        if let Some(bar) = quick_scroll(self.canvas, self.row, self.hidden) {
            let x = self.canvas.w - SCROLL_INSET - SCROLL_W;
            let ink = DIM_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: bar.y,
                w: SCROLL_W,
                h: bar.h,
                colour: [ink[0], ink[1], ink[2], 0.3],
            });
            let lit = crate::hud::HUD_INK.map(|c| f32::from(c) / 255.0);
            out.push(Draw::Rect {
                x,
                y: bar.thumb_y,
                w: SCROLL_W,
                h: bar.thumb_h,
                colour: [lit[0], lit[1], lit[2], 1.0],
            });
        }
        if let Some((tex, w, h)) = self.description {
            let y = self.canvas.h - MOUTH_H - h as f32 - DESCRIPTION_GAP;
            push(out, tex, self.canvas.centred(w as f32), y, w, h);
        }
    }
}

/// A row's label, with the pointer before it when it is the selected row.
fn push_label(
    out: &mut Vec<Draw>,
    faces: &QuickMenuFaces,
    (tex, w, h): (TexId, u32, u32),
    x: f32,
    y: f32,
    lit: bool,
) {
    push(out, tex, x, y, w, h);
    if lit {
        let (tex, pw, ph) = faces.pointer;
        let px = x + MENU_PAD as f32 - POINTER_GAP - pw as f32;
        push(out, tex, px, y - POINTER_BLEED as f32, pw, ph);
    }
}

fn push_scroll(out: &mut Vec<Draw>, canvas: Canvas, bar: QuickScroll) {
    let x = canvas.w - SCROLL_INSET - SCROLL_W;
    let ink = DIM_INK.map(|c| f32::from(c) / 255.0);
    out.push(Draw::Rect {
        x,
        y: bar.y,
        w: SCROLL_W,
        h: bar.h,
        colour: [ink[0], ink[1], ink[2], 0.3],
    });
    let lit = crate::hud::HUD_INK.map(|c| f32::from(c) / 255.0);
    out.push(Draw::Rect {
        x,
        y: bar.thumb_y,
        w: SCROLL_W,
        h: bar.thumb_h,
        colour: [lit[0], lit[1], lit[2], 1.0],
    });
}

/// The narrowest screen width, less room for the cheat's On/Off value.
const CHEAT_NAME_W: f32 = 360.0;
const CHEAT_NAME_MIN_PX: f32 = 22.0;

/// A cheat's name in the menu rows' type, smaller when it is long, and ending in an ellipsis when
/// even that does not fit.
pub fn cheat_name_face(name: &str, lit: bool) -> UndoFace {
    let colour = if lit { MENU_INK } else { DIM_INK };
    let Some(font) = text::label_font() else {
        return quick_text_face(name, colour);
    };
    let layout = text::fit(font, name, CHEAT_NAME_W, 1, MENU_PX, CHEAT_NAME_MIN_PX);
    let mut line = layout.lines.first().cloned().unwrap_or_default();
    let whole = name
        .to_uppercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if line != whole {
        let fits = |l: &str| text::line_width(font, l, layout.px, layout.tracking) <= CHEAT_NAME_W;
        while !line.is_empty() && !fits(&format!("{line}…")) {
            line.pop();
        }
        line = format!("{}…", line.trim_end());
    }
    let layout = text::Layout {
        lines: vec![line],
        ..layout
    };
    let ink = text::line_width(font, &layout.lines[0], layout.px, layout.tracking);
    let w = ink.ceil() as u32 + 2 * MENU_PAD;
    let mut rgba = vec![0u8; (w * MENU_H * 4) as usize];
    text::draw_centred(&mut rgba, w, MENU_H, &layout, colour);
    UndoFace { rgba, w, h: MENU_H }
}

/// The Cheats page over the game: a row per cheat with its On or Off, laid out, lit and scrolled
/// like the settings pages.
pub struct CheatPage<'a> {
    pub selected: usize,
    pub on: &'a [bool],
    /// Each cheat's name, dim and lit.
    pub names: &'a [[(TexId, u32, u32); 2]],
    pub faces: Option<&'a QuickMenuFaces>,
    pub footer_top: f32,
    pub canvas: Canvas,
}

impl CheatPage<'_> {
    pub fn draw(&self, out: &mut Vec<Draw>) {
        out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w: self.canvas.w,
            h: self.footer_top,
            colour: [0.0, 0.0, 0.0, GROUND_SCRIM],
        });
        let Some(faces) = self.faces else {
            return;
        };
        let count = self.names.len().min(self.on.len());
        let (start, len) = window(self.selected, count, QUICK_VISIBLE);
        let top = (LEGEND_Y - QUICK_PITCH * len as f32) / 2.0;
        let right = self.canvas.w - QUICK_EDGE;
        for i in start..start + len {
            let y = top + QUICK_PITCH * (i - start) as f32 + TYPE_DROP;
            let lit = i == self.selected;
            push_label(
                out,
                faces,
                self.names[i][lit as usize],
                QUICK_LABEL_X - MENU_PAD as f32,
                y,
                lit,
            );
            let value = QuickValue::flag(self.on[i]);
            if let Some(v) = faces.values.get(value.index()) {
                let (tex, w, h) = v[lit as usize];
                push(out, tex, right + MENU_PAD as f32 - w as f32, y, w, h);
            }
        }
        if let Some(bar) = scroll_bar(top, len, count, self.selected) {
            push_scroll(out, self.canvas, bar);
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MenuGround {
    pub tex: TexId,
    pub w: u32,
    pub tint: f32,
}

pub fn draw_menu_ground(canvas: Canvas, ground: Option<MenuGround>, out: &mut Vec<Draw>) {
    let (w, h) = (canvas.w, canvas.h);
    match ground {
        Some(ground) => {
            out.push(Draw::Part {
                x: 0.0,
                y: 0.0,
                w,
                h,
                tex: ground.tex,
                alpha: 1.0,
                uv: canvas.cover(ground.w as f32),
            });
            if ground.tint > 0.0 {
                out.push(Draw::Rect {
                    x: 0.0,
                    y: 0.0,
                    w,
                    h,
                    colour: [0.0, 0.0, 0.0, ground.tint],
                });
            }
            out.push(Draw::Rect {
                x: 0.0,
                y: 0.0,
                w,
                h,
                colour: [0.0, 0.0, 0.0, GROUND_SCRIM],
            });
        }
        None => out.push(Draw::Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
            colour: opening(),
        }),
    }
}

pub const QUICK_VISIBLE: usize = 6;

const PANEL_VISIBLE: usize = 3;

pub(crate) const SCROLL_INSET: f32 = 12.0;

pub(crate) const SCROLL_W: f32 = 4.0;

#[derive(Copy, Clone, PartialEq, Debug)]
pub struct QuickScroll {
    pub y: f32,
    pub h: f32,
    pub thumb_y: f32,
    pub thumb_h: f32,
}

fn scrolls(page: &[QuickRow]) -> bool {
    [
        &QuickRow::CONTROLS[..],
        &QuickRow::SHORTCUTS,
        &QuickRow::GENERAL,
        &QuickRow::PLAY_SCREEN,
        &QuickRow::SYSTEM,
    ]
    .contains(&page)
}

pub fn visible_rows(canvas: Canvas) -> usize {
    QUICK_VISIBLE + (canvas.inset_y() * 2.0 / QUICK_PITCH).max(0.0) as usize
}

pub fn legend_y(canvas: Canvas) -> f32 {
    LEGEND_Y + canvas.h - OUT_H as f32
}

fn visible(canvas: Canvas, page: &[QuickRow]) -> usize {
    match page == QuickRow::PLAY_SCREEN {
        true => PANEL_VISIBLE,
        false => visible_rows(canvas),
    }
}

pub fn quick_window(canvas: Canvas, selected: QuickRow, hidden: &[QuickRow]) -> (usize, usize) {
    let count = selected.shown(hidden).len();
    let fits = visible(canvas, selected.page());
    if !scrolls(selected.page()) || count <= fits {
        return (0, count);
    }
    window(selected.position(hidden), count, fits)
}

pub fn quick_scroll(
    canvas: Canvas,
    selected: QuickRow,
    hidden: &[QuickRow],
) -> Option<QuickScroll> {
    let shown = selected.shown(hidden);
    let (start, len) = quick_window(canvas, selected, hidden);
    if len >= shown.len() {
        return None;
    }
    let y = quick_row_top_at(canvas, shown[start], selected, hidden);
    scroll_bar(y, len, shown.len(), selected.position(hidden))
}

pub fn quick_row_top_at(
    canvas: Canvas,
    row: QuickRow,
    selected: QuickRow,
    hidden: &[QuickRow],
) -> f32 {
    let (start, len) = quick_window(canvas, selected, hidden);
    let held = match row.page() == QuickRow::WIFI {
        true => QuickRow::WIFI.len(),
        false => len,
    };
    let rows = QUICK_PITCH * held as f32;
    let top = match row.page() == QuickRow::PLAY_SCREEN {
        true => canvas.h - MOUTH_H - PANEL_GAP - rows,
        false => (legend_y(canvas) - rows) / 2.0,
    };
    top + QUICK_PITCH * (row.position(hidden) as f32 - start as f32)
}

pub fn quick_row_top(canvas: Canvas, row: QuickRow, hidden: &[QuickRow]) -> f32 {
    quick_row_top_at(canvas, row, row, hidden)
}

fn push(out: &mut Vec<Draw>, tex: TexId, x: f32, y: f32, w: u32, h: u32) {
    out.push(Draw::Tex {
        x: x.round(),
        y: y.round(),
        w: w as f32,
        h: h as f32,
        tex,
        alpha: 1.0,
    });
}

fn window(at: usize, count: usize, fits: usize) -> (usize, usize) {
    if count <= fits {
        return (0, count);
    }
    (at.saturating_sub(fits / 2).min(count - fits), fits)
}

fn scroll_bar(y: f32, len: usize, count: usize, at: usize) -> Option<QuickScroll> {
    if len >= count {
        return None;
    }
    let h = QUICK_PITCH * len as f32;
    let thumb_h = h / count as f32;
    let along = at as f32 / (count - 1) as f32;
    Some(QuickScroll {
        y,
        h,
        thumb_y: y + (h - thumb_h) * along,
        thumb_h,
    })
}
