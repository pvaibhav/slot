# slotty

slotty is an independent fork of Brandon Kowalski’s [slot](https://github.com/slot-cfw/slot)
for Game Boy, Game Boy Color and Game Boy Advance games.

[Download slotty](https://github.com/pvaibhav/slot/releases/latest) · [Wiki](https://github.com/pvaibhav/slot/wiki)

> [!IMPORTANT]
> ROMs must be unzipped. slotty does not read `.zip` or `.7z` files.

The user guide is upstream's, at [slot-cfw.fyi](https://slot-cfw.fyi). Upstream's release
notes are in the [changelog](CHANGELOG.md).

## What this fork adds

Each feature links to a [wiki](https://github.com/pvaibhav/slot/wiki) page with screenshots, how it works, and what we measured.

- **[Lower input lag with automatic 120 Hz](https://github.com/pvaibhav/slot/wiki/120-Hz-and-run-ahead)** on supported RG SP, RG34XX SP, and RG34XX
  panels. Other panel revisions keep their existing refresh rate.
- **[Automatic CPU scaling](https://github.com/pvaibhav/slot/wiki/CPU-speed-and-battery)** with `schedutil` for GB, GBC, arqGBA, gpSP, and paused play.
  Running GBA games on mGBA use `performance` to keep frames on time.
- **arqGBA is the default GBA core**, running full speed under `schedutil` with cheats and GBA link cable support.
  Press Start on any cart to switch cores; battery saves work across all cores.
- **[Authentic LCD shaders](https://github.com/pvaibhav/slot/wiki/Authentic-shader)** recreate the reflective screens' colours, pixel grid, ghosting,
  and glass, with shadows from the dots and bezel. Game Boy offers Game Boy, Pocket, and
  Light models. The default bezel is cut from Harlequin's dmg-3x art, with its glass and
  power light. Pick **Authentic** under **Settings > Screen > your system > Shader**.
  **Reflection** in the same menu turns the glass's reflection off and keeps its shade.
  The shaders are also [available for NextUI](https://github.com/pvaibhav/authentic-shaders).
- ~~**LCD ghosting / interframe blending.**~~ Included upstream since **v1.10.0**
  as **Frame Blending** under Settings > Screen.
- ~~**[Frame Blending on the GPU.](https://github.com/pvaibhav/slot/wiki/GPU-frame-blending)**~~ Included upstream since **v1.16.0**.
  Mix and Ghosting work across cores, including gpSP and Gambatte. Authentic keeps its model-specific LCD response.
- **[Colour calibration](https://github.com/pvaibhav/slot/wiki/Panel-colour-calibration)** for the RG SP and RG34XXSP panels, based on an accurate 3x1D LUT
  measured by me. Both white point and gamma curve are corrected. Currently no other firmware
  has this!
- ~~Holding POWER **shuts down** directly, without showing a menu.~~
  Included upstream since **v1.8.0**. Restart is available from Settings > System > About with X.
- ~~**Home Wi-Fi.**~~ Included upstream since **v1.13.0** as the **Network** menu. Join your
  network from **System > Wi-Fi**. slotty deletes the old `Config/wifi.toml` on first start.
- **[Wi-Fi stays connected while you play.](https://github.com/pvaibhav/slot/wiki/RetroAchievements#wi-fi-during-a-game)** If Wi-Fi is connected when you put a cart in, it
  stays connected, so RetroAchievements stay online. slotty never starts a connection during a
  game, because a scan can stall frames.
- ~~**Online cart label scraping.**~~ Included upstream since **v1.13.0** as **Fetch Missing
  Art** under Network. No Wi-Fi? Put `Artwork.pack` from the release page in your card's
  `Labels` folder and slotty labels your carts from that instead. It holds 5,472 labels for
  GB, GBC and GBA in one download. See [Cart labels](https://github.com/pvaibhav/slot/wiki/Cart-labels).
- **[RetroAchievements.](https://github.com/pvaibhav/slot/wiki/RetroAchievements)** You can earn softcore GB, GBC, and GBA achievements, online or offline.
  Put your account in `Config/retroachievements.toml` for this to work. slotty caches all your
  games' achievements while Wi-Fi is connected. Once that sync is done, you can play away from
  Wi-Fi and keep what you earn. It syncs when Wi-Fi connects again. When you play
  with Wi-Fi connected, your achievements sync in real time with rich presence.
  A holographic trophy seal on a cart's label shows it's ready to earn achievements offline.
- ~~**Linking over home Wi-Fi.**~~ Removed. Links use upstream's direct link, which needs no
  network. Wi-Fi is off during a link, and achievements you earn then sync after it ends.
- **[Cheats.](https://github.com/pvaibhav/slot/wiki/Cheats)** Put `Cheats.pack` from the release page in `Cheats/`, and a game's cheats from the
  libretro database appear under **Cheats** in its in-game menu, each with an On/Off switch.
  slotty remembers which are on for each game. To use your own, add a RetroArch `.cht` file named
  after the ROM to `Cheats/GBA`, `Cheats/GB` or `Cheats/GBC`. Cheats need the mGBA or arqGBA core.
  Gambatte, the default Game Boy core on new cards since v1.14.0, has no cheats yet.
- ~~**Network time from BaseOS and `slot.local` beside the device's own name.**~~ Included
  upstream since **v1.15.0**. **Set Automatically** uses BaseOS's network time, and Gamebit
  answers at `slot.local` alongside `<hostname>.local`, with a numbered name on conflicts.
- **[Updates from this fork.](https://github.com/pvaibhav/slot/wiki/Updates-and-releases)** System > Check for Updates installs this fork's releases, never
  upstream's.

Your Frame Blending choice carries over when you update.

With Authentic, GB and GBC games run smoothly at a lower CPU speed, which saves battery.
GBA games on mGBA run at full speed so they stay smooth.

## How to configure

Join your Wi-Fi network from **Settings > System > Wi-Fi** in the shelf menu. For RetroAchievements, the release
includes `Config/retroachievements.toml.example`. Remove `.example` from the name, and fill in
your account. Everything else is automatic.

## Versions

A release of this fork uses upstream's version with a suffix. `v1.4.0-pvaibhav.1` is the
first release built on upstream 1.4.0, and `v1.4.0-pvaibhav.2` would be the second.

## Which version should I install?

Install [slotty v1.16.1-pvaibhav.1](https://github.com/pvaibhav/slot/releases/tag/v1.16.1-pvaibhav.1)
on all supported devices. Older installations get this version first through **Check for Updates**.

- **RG SP, RG 34XX and RG 34XXSP** will get newer slotty releases starting with 1.17.0.
- **Other devices** stay on v1.16.1-pvaibhav.1. BaseOS updates continue independently on both channels.

The ZIP and system files keep their original names so existing installations can update in place.

---

# What does it look like?

Authentic on Game Boy, Game Boy Color and Game Boy Advance, rendered from captured game
frames at 720×480 with this release's shaders and bezels.

<p align="center">
<img src=".github/resources/screenshots/authentic-gb.png" width="32%" alt="Metroid II on the Authentic Game Boy screen, green panel and blue-green dots, in the grey dmg-3x bezel with its battery light">
<img src=".github/resources/screenshots/authentic-gbc.png" width="32%" alt="Super Mario Bros. Deluxe on the Authentic Game Boy Color screen, dark reflective colours and pixel grid, in the black Pocket bezel">
<img src=".github/resources/screenshots/authentic-gba.png" width="32%" alt="Advance Wars on the Authentic Game Boy Advance screen, cool reflective colours and pixel grid">
</p>

<p align="center">Game Boy · Game Boy Color · Game Boy Advance</p>


<p align="center">
<img src=".github/resources/screenshots/carousel.gif" width="48%" alt="Scrolling the cart carousel across the Game Boy Advance, Game Boy and Game Boy Color shelves">
<img src=".github/resources/screenshots/core-picker.gif" width="48%" alt="Flipping a cart to its circuit board to choose mGBA, arqGBA or gpSP">
</p>

<p align="center">
<img src=".github/resources/screenshots/link.gif" width="96.5%" alt="Two SPs racing in Mario Kart over the emulated link">
</p>

---

# Supported Devices

| Device                | Since Version |
|-----------------------|---------------|
| Anbernic RG SP        | Always        |
| Anbernic RG 34XX      | 1.4.0         |
| Anbernic RG 34XXSP    | 1.4.0         |

## Devices staying on 1.16.1

| Device                | Since Version |
|-----------------------|---------------|
| Anbernic RG 35XXSP    | 1.5.0         |
| Anbernic RG 35XX Plus | 1.5.0         |
| Anbernic RG 35XX-H    | 1.7.0         |
| Anbernic RG 35XX Pro  | 1.15.0        |
| Anbernic RG 28XX      | 1.6.0         |

---

# AI Disclosure

From upstream:

The Rust frontend, and the SVGs on [slot-cfw.fyi](https://slot-cfw.fyi), were put together by Claude.
I reviewed everything that was produced. All documentation is 100% free-range, meatbag prose.

My goal with this project was to recreate the feeling of playing my GBA SP in the back seat as a kid,
but with a few modern creature comforts.

Nothing about this project is exciting or groundbreaking from a technological perspective, and as a
result, I delegated the glue code. mGBA, gpSP and Gambatte have been around forever and are the true stars of
this show. The incredible skeuomorphic art is the work of [Markus](https://github.com/MarkusMaribu), an
artist who saw the bare-bones version and offered to dress it up.

I understand if my use of AI is a dealbreaker for you. Just know it's the least interesting part of
what's here.

This fork's additions were written with AI assistance too.

Figured I should share the end result of all the wasted water. ✌🏻

---

# Spread Joy!

I've spent a lot of time building slot.

If you enjoy using it and feel inclined to pay it forward, go do something nice for someone! ❤️
