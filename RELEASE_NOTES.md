# v1.16.0-pvaibhav.3

### Core update: armGBA is now arqGBA

- Updated the default GBA core from armGBA to the latest upstream **arqGBA** (including its new Game Boy / Game Boy Color engine). The core picker and About screen now show **arqGBA**.
- **Save-state note:** Prior armGBA save states are not compatible with arqGBA. Battery saves (`.sav`) and real-time clocks (`.rtc`) stay compatible, and Slot automatically moves any refused resume state aside (`resume-refused-*.state`) and starts from your battery save.
- Fixed Game Boy Color real-time clocks in arqGBA so time advances properly across resume states, and converted arqGBA RTC data cleanly when switching back to mGBA.

### RetroAchievements and Wi-Fi

- Sped up on-device achievement sync: badges now download only for locked achievements in the active game instead of the entire library. You can also set `badges = false` in `Config/retroachievements.toml` to skip badge downloads completely.
- Improved Wi-Fi recovery during RetroAchievements sync: dropped connections and reconnects reset the HTTP client and retry cleanly instead of getting stuck offline.
- Reconciled local unlocks when achievements are reset on the RetroAchievements website so reset achievements can be earned again.
- Ejecting a solo cart no longer tears down home Wi-Fi when no link session is active.

### Display, shaders, and controls

- Hardened the H700 120 Hz panel switch: synced register writes to VBLANK, polled PLL lock, verified TCON scanout with automatic fallback to 60 Hz, and blanked the backlight during the cold-boot switch.
- Added dithering to Authentic LCD glass and bezel shading to eliminate dark-scene banding.
- Added the active display refresh rate (60 Hz / 120 Hz) to **Settings > Screen > General** and the **About** sticker.
- Fixed the quick-menu clock and battery text colour in the light theme.
- Added `L3`, `R3`, and right analog stick directions to **Settings > Controls** on dual-stick BaseOS handhelds.

Update from **System > Check for Updates**, or copy the contents of `slot-v1.16.0-pvaibhav.3/` from the release ZIP onto SD2.

`Cheats.pack` and `Artwork.pack` are unchanged. If you’re installing them for the first time, put the attached packs in `Cheats/` and `Labels/`.

See the [upstream changelog](https://github.com/slot-cfw/slot/blob/v1.16.0/CHANGELOG.md) for all upstream changes.
