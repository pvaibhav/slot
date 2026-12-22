# Changelog

## [1.17.0](https://github.com/slot-cfw/slot/releases/tag/v1.17.0)

- slot is back to its roots: fewer settings, and the ones that stayed are mostly button shortcuts.
- slot now runs only on 3:2 screens: the RG SP, RG 34XX and RG 34XXSP. Other devices show a message and stay on v1.16.1, their last version.
- Brightness, Blue Light, Color Correction and the Game Boy palette are shortcuts only: Select+Up/Down, Select+Left/Right, Select+Y and Select+L2/R2. Rebind them in Settings → Controls → Shortcuts. The Screen settings are gone.
- Overlays are one file per system: `Overlays/GBA.png`, `Overlays/GB.png` and `Overlays/GBC.png`, shown over every game of that system. A Game Boy overlay replaces slot's own frame. Files in `Bezels/` and in the `Overlays/GBA`, `Overlays/GB` and `Overlays/GBC` folders are no longer used. Gamebit's Overlays tab saves the file for you.
- Game Boy and Game Boy Color stretch now fills the screen. L1/R1 still switch a game between actual size and stretch.
- Shaders, Scale, Frame Blending, Saturation and Contrast are fixed. GBA uses the LCD shader and Game Boy uses Simpletex.
- The Game settings page is gone. Fast forward runs at 6×, rewind and rumble are on, and games resume on insert and on power on.
- Settings has four pages: General, Controls, Tools and About. Wi-Fi and Date & Time moved to General, and Check for Updates moved to Tools.
- Controls has In-Game buttons and Shortcuts. Shelf and Collections keys are fixed.
- Kid Mode, Game Titles, Battery Display and the Lid Off timer are gone. The battery shows its icon and percentage, and a closed lid powers off after 3 minutes.
- Link invites and Nickname are gone. Link play is Host and Join over Wi-Fi again.
- The in-game menu has no settings. When there is nothing in it, a tap of Menu shows the clock and battery for a moment instead.

## [1.16.0](https://github.com/slot-cfw/slot/releases/tag/v1.16.0)

- Carts with no label art now get their title handwritten on the plastic in black or white marker.
- Link play works with Kid Mode. When you host a game that's on a kid's card, an invite pops up on their screen with your nickname and the game.
- Nickname is a new setting, the name other players see when you host a link.
- Link messages are clearer, and say what to do next.
- Frame Blending runs on the GPU under every core, so Ghosting now works on gpSP and Gambatte too, not just mGBA. (@pvaibhav)
- Overlays: drop a `.png` into `Overlays/GBA`, `Overlays/GBC` or `Overlays/GB` and pick it in the Overlay row of that system's Screen page. A `_tile.png` repeats across the game, any other overlay covers the whole screen. No overlays are included with slot.
- Sound plays through a USB-C audio adapter when one is plugged in. (@machomano11)
- The Turbo Buttons setting is gone. To turn turbo off, clear Turbo A and Turbo B in Settings → Controls.
- A screenshot thumbnail that was still loading when you left the gallery now shows when you come back. (@ErioGH)

## [1.15.3](https://github.com/slot-cfw/slot/releases/tag/v1.15.3)

- Auto Load State was split into two rows: Resume on Insert and Resume on Power On. Having these two behaviors split allows for all the combinations that y'all have requested.
- The Shelf wallpaper option is now called Per Shelf. A shelf or collection without its own file shows `Default.png` from `Wallpapers/`, or a black background if there isn't one.
- With Wallpaper set to Per Shelf, a collection without its own wallpaper no longer shows `Favorites.png`.
- slot's bundled wallpapers are now seeded as `Slot.png` and `Slot Blur.png` in `Wallpapers/`, so you can delete them like any other wallpaper. Random and Per Shelf no longer fall back to slot's bundled wallpaper.
- Battery Display in Settings → System shows the battery as an icon, a percentage or both. The settings menu is regrouped.
- Changing Wallpaper Tint now shows the shelf for a moment with the new tint.
- The settings menu on the shelf now shows the battery and clock in the top corners, like the in-game menu.

## [1.15.2](https://github.com/slot-cfw/slot/releases/tag/v1.15.2)

- Load State on Insert is now Auto Load State, with a new Power On option. Carts you insert start fresh, but powering on still picks up the game you were playing. On and Off are now Always and Never. Save State on Eject is now Eject Save State.
- With Wallpaper set to None, Cart Studio's cutting mat now slides in once instead of appearing twice.

## [1.15.1](https://github.com/slot-cfw/slot/releases/tag/v1.15.1)

- With Game Titles on, the game's title now fades out instead of staying on top when editing a collection.

## [1.15.0](https://github.com/slot-cfw/slot/releases/tag/v1.15.0)

- Collections let you group games across systems. Hold Y on a game to add it to one, or hold SELECT to pick several and press START. Collections stack behind Favorites on L2 / R2, or set Settings → Shelf Mode to Collections to give each its own spot in the row. On a collection, hold Y to take a game out, press X to move a game, and hold X to move the whole collection.
- Game Boy Advance Video now sits behind Game Boy Advance. Press L2 / R2 on the GBA shelf to switch between them, and slot comes back to the one you used last.
- Kid Mode is a new setting in Settings → General. It locks down slot so a kid can only pick a game and play it.
- GBA games with a clock on the cart, like Boktai and Pokémon Ruby, Sapphire and Emerald, now read the time in your city instead of UTC.
- Rumble works in Gambatte, for Game Boy carts with a motor like Pokémon Pinball.
- ROMs with a space or a dot at the end of the name, like `Super Mario Land .gb`, are renamed at boot. Their saves, labels, favorites and collections are also renamed. These filenames were causing issues with save state folder creation and fired off the scary red banner.
- slot.local now answers alongside the BaseOS hostname, and slot uses BaseOS's network time instead of its own. The Gamebit receipt prints the name the device answers to, and A skips the print.
- The LCD3x shader is now called LCD. On 4:3 devices it draws its stripes to fit the screen, so they no longer band and shimmer at GBA's 2.67x. 3:2 devices keep LCD3x as it was.
- A GBA game and a Game Boy game with the same name now each keep their own core, and START opens the right board for each.
- Pikachu talks again in Pokémon Yellow, on both Gambatte and mGBA. The Game Boy pop fix in 1.14.0 had silenced his voice.
- The no-network notice fits on screen.

## [1.14.0](https://github.com/slot-cfw/slot/releases/tag/v1.14.0)

- Gambatte is a new core for Game Boy and Game Boy Color, and the default on new cards. Existing cards stay on mGBA. Press START on a Game Boy cart to switch cores. Saves and the clock carry over between them.
- Game Boy and Game Boy Color audio no longer pops going into and out of silence, on both Gambatte and mGBA.
- Brightness has six new software steps below the lowest backlight level.
- Press X on the shelf to take a game off Recents. It can be rebound under Settings → Controls → Shelf as Remove Recent.
- Large shelves scroll more smoothly. slot keeps an index of ROM headers and a faster label cache, so moving along the shelf no longer reads ROMs or source labels. Existing label caches are converted, not redrawn.
- slot keeps a log of the last five link attempts in `Logs/slotlink.log`.

## [1.13.0](https://github.com/slot-cfw/slot/releases/tag/v1.13.0)

- OTA Updater: Open the menu on the shelf and pick Network → Check for Updates. It checks if there is a new release of slot or BaseOS.
- Network is a new menu for Wi-Fi. It lists your saved networks, with Scan for Networks at the bottom to join a new one. A network that rejects your password offers to try another, and isn't saved.
- Gamebit is a web UI for managing the card over Wi-Fi. Start it from Network, then go to `slot.local` and enter the pin or scan the QR code. You can add and remove games, saves, labels, guides, BIOS files and the boot logo, and browse the card's files.
- On device Cart Studio where art can be fetched over Wi-Fi. Fetch Missing Art on the Network page gets labels for every game without one.
- Set Automatically is a new row in Date & Time when Wi-Fi is set up. It keeps the clock right from network time.
- `Shelf` is a new Wallpaper option that follows the shelf you're on.
- slot now loads RetroArch's compressed saves.
- Guides can wrap to the screen. Press X to turn it on, and each guide remembers its place, size and wrap setting.
- Shimmerless shader is hidden for GBA on 3:2 screens as it has no effect.

## [1.12.0](https://github.com/slot-cfw/slot/releases/tag/v1.12.0)

- Boktai's solar sensor works on mGBA. The sun follows the clock: none at night, brightest at noon. Sunlight Up and Sunlight Down are new shortcuts to set it by hand for the current session.
- Shimmerless is a new shader on every system. It keeps pixels sharp and gives each one the same width, so the picture doesn't shimmer as it scrolls when the screen isn't a whole multiple of the game.
- Saturation and Contrast are new rows in Settings → Screen → General and on the in-game Screen page. Both go from Off to 9 and apply to the whole screen.
- A bezel can be made for one Scale by ending its name with `_spscreen`, `_integer` or `_fit`. It only shows under Bezel while that Scale is picked, and changing Scale switches to the version with the same name.
- A bezel that's solid from just under the game to the bottom edge, like AGS-102, now puts the game at the top of the screen on 640×480 devices, for GBA, Game Boy and Game Boy Color.
- The Default Game Boy Color bezel in Fit on 640×480 devices shows just the power light, without the cut-off POWER label beside it.
- Reset Game is a new shortcut that starts the game over from power on.
- Game guides: put a `.txt` with the game's name in `Guides/GBA`, `Guides/GB` or `Guides/GBC`, and Guide shows up in the in-game menu.
- Game Boy and Game Boy Color games on mGBA no longer flash a frame of stray tiles and sprites when the screen comes back on, as in Pokémon Pinball when the ball moves between the top and bottom of the table.
- Frame Blending's LCD Ghosting is now called Ghosting, and the Fast Forward Toggle shortcut is now FF Toggle, so both fit on 640×480 screens. A long button combo is drawn smaller instead of running into its row's name.

## [1.11.0](https://github.com/slot-cfw/slot/releases/tag/v1.11.0)

- Headphones no longer buzz a few seconds after the sound stops. slot keeps the audio device open while headphones are in.
- slot leaves the CPU at its full fixed speed again, as it did in 1.9.0. `schedutil` will have to be revisited.
- Fast Forward Toggle is a new shortcut. One press turns fast-forward on and the next turns it off. It's unbound by default.
- Fast Forward has a 1.5x speed, for games where 2x is too fast.

## [1.10.0](https://github.com/slot-cfw/slot/releases/tag/v1.10.0)

- Screenshots: Press SELECT + X while you play. Once you take one, you can pick Screenshots in the in-game menu to view them. They're saved as `.png` in `Screenshots/`.
- Scale, a new row on each system's Screen page, sets how big the picture is.
- Stretch, on the Game Boy and Game Boy Color Screen pages, sets how far L1 stretches: Classic, matching GBA SP behavior of only widening, or Full Screen.
- The Default Game Boy and Game Boy Color bezels have additional versions that fit the Integer and Fit modes.
- Frame Blending can be toggled on each system's Screen page. This smooths games that flicker sprites every other frame. Mix blends each frame with the last; LCD Ghosting, on mGBA only, leaves a fading trail like the original screens.
- Date & Time takes a city instead of an offset from UTC, and moves the clock for daylight saving on its own. A new Clock row allows you to pick 24-hour or 12-hour time.
- Game Boy Advance Video carts get their own shelf when placed in `Games/GBAV`. Game Boy Player support is disabled for this shelf.
- Removed the last brightness step that turned the backlight completely off.
- Powering off or restarting closes the audio device first.
- The jumped-to letter on the shelf is drawn at the title size.

## [1.9.0](https://github.com/slot-cfw/slot/releases/tag/v1.9.0)

- mGBA no longer crashes on an empty resume state, which a card repair can leave behind. Booting with that cart in the slot crashed slot every time.
- Saves, states, settings and slot's log reach the card as soon as they are written, not up to 30 seconds later. That shrinks the window in which pressing reset or the battery dying can leave the card read-only.
- A game's own save is written to the card every minute while it plays. The resume state is written every 5 minutes instead of every minute.
- If a game takes slot down while it loads, slot starts on the shelf next time instead of loading it again.
- A core that stops answering no longer freezes slot. Saving waits at most 2 seconds for it, and ejecting at most 10 before slot restarts.
- Caching New Labels no longer stays up forever on a label it cannot read. After 20 seconds without progress the shelf comes up, and a label that crashes its decoder is skipped.
- GBA can use your own bezels on 640x480 devices. Add .png files to `Bezels/GBA` and pick one in Settings > Screen > Game Boy Advance > Bezel. On 720x480 devices a GBA game fills the screen, so there is no bezel.
- A card repair no longer hangs on a card too damaged to check. Each step is given up on after a time limit, the repair reports that it failed, and the device restarts.
- For 30 seconds after a save or a load, the in-game menu now offers Undo Save or Undo Load under Resume. This option is also accessible with X on the state switcher screen.

## [1.8.1](https://github.com/slot-cfw/slot/releases/tag/v1.8.1)

- Game Boy games on an MBC2 cartridge, such as Kirby's Pinball Land, no longer freeze after the boot screen. mGBA crashed on the first read of their save RAM; slot now builds it with upstream's fix.
- Load State on Insert, a new row on the Gameplay page, decides whether putting a cart in, or booting with one in the slot, loads its state. Auto Save on Eject is renamed Save State on Eject and only decides whether ejecting saves one.
- Holding Up or Down to jump through the shelf a letter at a time no longer empties the shelf.
- The BaseOS startup sound plays again. slot no longer takes the speaker while it boots, only once it has something to play.
- Save states and rewind are smaller: slot no longer keeps the extra space mGBA sets aside before a game finds its save chip. Metroid Fusion's states drop from 528 KB to 430 KB.
- Fast Forward can be set to Off, so holding it does nothing.

## [1.8.0](https://github.com/slot-cfw/slot/releases/tag/v1.8.0)

- Controls are remappable. Split between three categories: In-Game buttons, Shortcuts, Shelf keys. All three are global.
- The in-game menu and the shelf menu share the carousel footer, with button art legends that follow the light and dark themes. (@MarkusMaribu)
- Game audio plays at 48 kHz through a filtered resampler, so high frequencies no longer fold back as grit. mGBA benefits most.
- When the SD card turns read-only, SELECT + START repairs it: slot steps aside, checks FAT32 or exFAT, and restarts.
- Power off, including the shutdown after the lid has been closed for 3 minutes, no longer hangs on a black screen: the Wi-Fi driver is unloaded first, as Restart already does.
- If slot stops responding with the lid closed, a separate watcher powers off a minute after the Lid Off time.
- Run-Ahead is removed. It scrambled saves in games with a 128 KB flash chip, such as Super Mario Advance 4. May revisit in the future.
- Turbo A and Turbo B have their own rows on the In-Game controls page and can be moved off X and Y.
- Shortcuts and shelf keys take any two buttons held together, such as L1+R1. In a game the first button still reaches the game at once; the second fires the shortcut. SELECT, START and MENU only work as the first button.
- Setting a control that something else already uses shows a warning naming it, such as "Same as Fast Forward", and marks both rows with a warning triangle.
- Loading a state while a game is saving to a 128 KB flash chip no longer writes the save into the wrong half of the chip.
- The cart insertion animation no longer stutters, and a large ROM still loading after the cart seats powers the screen on to a blank panel that brightens until the game appears.
- On Anbernics with a left stick, the stick works as the D-pad. Left Stick as D-Pad on the Gameplay page turns it off.
- `Labels/`, `Wallpapers/` and `Bezels/` each hold a `README.txt` with the sizes and formats they take, and the site's Shelf questions cover them too.
- On 640x480 devices a 640x480 wallpaper and a 640x480 bezel now show pixel for pixel. Both used to be scaled to 720x480 first. Bezels, including the default Game Boy and Game Boy Color ones, now reach the top and bottom of the screen.
- Brightness and Blue Light have their own rows: Settings → Screen → General on the shelf, and at the end of the in-game Screen page.
- One Palette row on the Game Boy screen page replaces the Palettes switch: Auto, then mGBA's 48 palettes. Every choice changes a running game at once, including Grayscale for plain monochrome, and SELECT + L2 / R2 step through the same list.
- slot no longer writes a full memory dump to the SD card when it crashes. The last 5 crash logs are kept.
- Power off and Restart write everything to the card before unloading the Wi-Fi driver, and give the driver 5 seconds, so a driver that hangs can no longer leave unsaved data behind.
- The resume state is not rewritten when nothing changed, and files a power cut left half-written are cleaned up at boot.
- The boot partition is only opened for writing when the boot logo changes.
- The card repair waits for a charge below 20% battery, and runs fsck until the card comes back clean instead of reporting a card it fixed as failed.
- The red card alarm no longer clears when an unrelated write succeeds, and a failed save state raises it too.
- Deleting a save state asks first: Y opens the question, X deletes and B keeps it.

## [1.7.0](https://github.com/slot-cfw/slot/releases/tag/v1.7.0)

- The slot, carts and shelf now have a skeuomorphic effect, with light and dark themes and bundled wallpapers. Huge thanks to Markus for this amazing work! (@MarkusMaribu)
- An in-game menu: tap MENU to pause the game behind it. A double tap still goes straight to States.
- Favorites: Y stars a cart onto its own shelf. (@diluno)
- A Recents shelf of the last 10 games, switched on from Settings -> General.
- slot remembers the shelf and cart at power off and boots back onto them.
- Per-platform bezels. Markus again! (@MarkusMaribu)
- On 4:3 panels the shelf fills the screen. (@diluno)
- Game Titles on the General page fades the shelf name into the selected game's name.
- A 1 frame run-ahead setting for GBA games on mGBA. (@454135431515)
- Wallpaper Tint darkens your own wallpaper on the shelf.
- GBA, GB and GBC each get their own Shader and Color Correction rows. (@paulocoe-creator)
- LCD3x is offered for GB and GBC games. (@paulocoe-creator)
- Game Boy stretch now properly only widens the picture.
- The backlight steps follow a curve, so the low-end goes dimmer. (@flo333)
- Holding a direction repeats it in menus, the clock and the shelf letter jump, but never in play.
- RG 34XX uses its own chords for brightness and the menu display. (@paulocoe-creator)
- The RG 28XX picture is turned the way BaseOS says.
- Restart no longer hangs on a black screen: the WiFi driver is unloaded first.
- Muted play keeps its frame rate. (@flo333)
- Fast-forward no longer stutters on frames that take longer than average.
- gpSP no longer crashes when a crowded boot left its JIT cache unmapped.
- Core options follow the platform that is playing.
- Card logs moved into a `Logs` folder, and the session log rotates. Card alarms are logged too.

## [1.6.0](https://github.com/slot-cfw/slot/releases/tag/v1.6.0)

- Runs on the RG 28XX: its panel is mounted portrait, so slot turns the picture onto it. (@GamerAnim)
- Pokémon Pinball: Ruby & Sapphire rumble. mGBA now sees the game's Game Boy Player check. You still need to turn rumble on in game settings.
- A red alarm shows when the SD card turns read-only or a save fails to write.
- A new shortcut for mute: SELECT + VOL+ / VOL-. The 34XX has a fake volume wheel so VOL+ + VOL- isn't possible.
- Game Boy cartridge clocks are kept in the .sav.
- The GBA cartridge clock keeps running on gpSP while the game is off.
- Large libraries now should boot faster, and the first frame shows sooner.
- Games start faster: resting on a cart reads its ROM ahead, so big ROMs no longer wait on the SD card when you insert them.
- Wallpapers are dealt from a shuffled deck, so none repeats until all have shown.
- PNG art is turned the way its EXIF orientation tag says.
- When slot crashes it logs where, and keeps that run's log in `crash/` to attach to a bug report.
- The BaseOS startup sound no longer leaves slot silent.
- A user defined `Config/bootlogo.bmp` will take precedence over the shipped one.
- Cart shell, core and video mode files are now `.txt` instead of `.ini`, so Chrome on Windows opens them. slot renames them on first boot.
- The grid shader's lines stay even on the RG 34XX and at fractional scales, and the dot shader no longer darkens a white screen as much.

## [1.5.0](https://github.com/slot-cfw/slot/releases/tag/v1.5.0)

- Rumble regression fixed.
- The boot logo is built to the size of the one BaseOS installed, so it fits every panel instead of only 720x480.
- Runs on the RG 35XXSP: the picture fills the 4:3 screen's width and a GBA SP bezel sits underneath while a game plays.
- Screen shaders chosen per platform: Off, LCD3x, Grid or Dot for GBA, and Off, Grid or Simpletex for Game Boy and Game Boy Color.
- SELECT + B / A in game steps back and forth through the screen shaders. A game's own soft reset that holds SELECT with A or B no longer reaches it; hold A on the carousel to start a game fresh instead.
- New settings: auto save on eject, turbo buttons and rewind can each be switched off.
- Settings are grouped into Screen and Gameplay pages, and every value wraps from the last choice to the first.
- Label art is cached on the card, so the shelf no longer stutters building cart faces. New labels are cached once at boot behind a Caching New Labels screen.
- Named palettes for Game Boy games: turn on GB Palettes in the Screen settings, then SELECT + L2 / R2 in game steps back and forth through mGBA's 48 palettes.
- The speaker no longer buzzes while nothing is playing. slot lets go of the audio device after 3 seconds of silence and takes it back when sound starts. Thanks to flo333 for finding it.

## [1.4.0](https://github.com/slot-cfw/slot/releases/tag/v1.4.0)

- The volume bar shows a headphones icon while they are plugged in.
- Speaker and headphones keep their own volume and mute, and switch the moment you plug / unplug.
- Settings moved from `System/` to a new `Config/` folder, so replacing `System/` on update no longer resets them. slot moves them on first boot.
- The quick menu and power menu wrap from the last item to the first, and back.

## [1.3.0](https://github.com/slot-cfw/slot/releases/tag/v1.3.0)

- The SP boots to a slot logo instead of BaseOS's. slot installs `System/bootlogo.bmp` on first run and keeps the original as `bootlogo.baseos.bmp`.

## [1.2.2](https://github.com/slot-cfw/slot/releases/tag/v1.2.2)

- Fix for hitch in games caused by autosave. The autosave now writes to the card in the background.

## [1.2.1](https://github.com/slot-cfw/slot/releases/tag/v1.2.1)

- Shell colors from Cart Studio now apply to games with accented names.
- Clear GBA carts no longer show their circuit board above the label.

## [1.2.0](https://github.com/slot-cfw/slot/releases/tag/v1.2.0)

- Hold X for turbo A and Y for turbo B.
- Carts on the shelf are larger, and shrink into the slot as they go in.
- Carts are drawn at their real proportions, so full label scans fit without cropping.
- Jumping a letter with Up or Down shows the letter in the slot.
- Saves now stick for games whose save is smaller than the core first reports, such as Golden Sun on mGBA.
- The seated cart no longer shows through the slot as a game starts.
- SELECT reaches the game as soon as it can no longer be the start of a shortcut.

## [1.1.0](https://github.com/slot-cfw/slot/releases/tag/v1.1.0)

- Fast-forward runs several game frames per refresh, so it is properly fast, and rewind no longer records while fast forwarding.
- The About label credits BaseOS.

## [1.0.0](https://github.com/slot-cfw/slot/releases/tag/v1.0.0)

- Game Boy and Game Boy Color, each on its own shelf. L1 and R1 switch shelves, and carts are drawn at their own size in their own plastics.
- Two cores, mGBA and gpSP. Press START on a cart to open it and swap the chip.
- Link play between two RG SPs over WiFi: the link cable and the Wireless Adapter for Pokémon trades and Advance Wars, mGBA's link mode for Mario Kart, and Game Boy link for Tetris.
- A quick menu on the shelf for fast forward speed and sound, rumble, color correction, the date and time, and About.
- Game Boy games stretch to fill the screen with L1 and go back with R1.
- The real BIOS boot animation plays when the card has one.
- Per-cart shell colors, set in `cart_shell.ini`.
- Up and Down jump through the shelf a letter at a time.
- Your own folder layout on the card is kept, and slot runs on upstream BaseOS.

## [0.1.1](https://github.com/slot-cfw/slot/releases/tag/v0.1.1)

- The game holds still behind the power menu.
- Rewind records at every speed and replays exactly what happened.

## [0.1.0](https://github.com/slot-cfw/slot/releases/tag/v0.1.0)

- First release: a GBA-only shelf of cartridges with an insert scrape and clunk.
- The game in the slot resumes on the next boot. Closing the lid sleeps and saves.
- Save states with a switcher, rewind, fast-forward, brightness, blue light and volume.
- A power menu on a held POWER, and an About label.
