# Customization

## Cart labels

Drop a `.png` into the `Labels/{Platform}` folder with the same name as the ROM.

e.g. `Labels/GBA/Metroid Fusion.png` goes with `Games/GBA/Metroid Fusion.gba`.

| Cart           | Shape  | Suggested size |
|----------------|--------|----------------|
| GBA            | 1.94:1 | 1280×661       |
| Game Boy       | 1.13:1 | 1024×901       |
| Game Boy Color | 1.13:1 | 1024×901       |

slot will cache labels on the next boot after adding labels.

You don't have to make these by hand and can use the [Cart Studio](https://studio.slot-cfw.fyi) to fetch and apply
labels.

## Cart Studio on the device

Press <kbd>SELECT</kbd> on the shelf to open Cart Studio for the cart that is currently selected.

You can print a new label (requires Wi-Fi) and change shell color / finish.

## Cart shells

You can also customize the color and appearance of the cart shell.

To pick your own, add a line to `Labels/cart_shell.txt`:

```
Metroid Fusion = auto 6a3fa0 solid
```

That's the game's file name, then three words:

1. **Shape**: `auto`, `notched` or `rounded`. Only matters for Game Boy carts. `auto` uses the notched cart for original
   Game Boy games and the rounded one for Color-only games.
2. **Color**: six hex digits, no `#`.
3. **Finish**: `solid`, `clear` or `glitter`.

Keep all three options lowercase. A line slot can't read is skipped.

## Wallpapers

Drop a `.png` into `Wallpapers/` and pick it under Wallpaper in Settings → General.

slot puts its own wallpaper in the folder as `Slot.png`, with a blurred version as `Slot Blur.png`. They're
normal files: delete them and they stay gone. None leaves the shelf on a plain background.

Random picks one of your own wallpapers at boot. With none in `Wallpapers/`, the shelf stays plain.

Per Shelf changes the wallpaper as you move between shelves. Name a file after each shelf:

| Shelf                  | File                            |
|------------------------|---------------------------------|
| Game Boy               | `GB.png`                        |
| Game Boy Color         | `GBC.png`                       |
| Game Boy Advance       | `GBA.png`                       |
| Game Boy Advance Video | `GBAV.png`, otherwise `GBA.png` |
| Favorites              | `Favorites.png`                 |
| Recents                | `Recents.png`                   |

A shelf or collection without a file shows `Default.png`, or a plain background if there isn't one.

To give a [collection](collections.md) its own wallpaper, put a `.png` named after it in `Wallpapers/Collections/`,
like `Wallpapers/Collections/Puzzlers.png`. It shows behind that collection whatever your Wallpaper setting is.

Make it 720×480. Other sizes are scaled to fill the screen and cropped from the center.

If your wallpaper is too bright, the Wallpaper Tint setting can darken it a bit to make everything easier to read.

## Overlays

An overlay is an image drawn over every game of a system. Use one for a frame, a pixel grid or a screen texture.

Add one `.png` per system to `Overlays/`: `GBA.png`, `GB.png` or `GBC.png`. GBA Video uses `GBA.png`. There is nothing to pick.

Make it 720×480, the whole screen. Solid pixels cover the game like a frame, see-through pixels let the game show, and
half see-through pixels tint it. Other sizes are stretched to fill the screen.

Game Boy and Game Boy Color games have slot's own frame when there is no file. Adding `GB.png` or `GBC.png` replaces it.

Delete the file to go back.

## Boot logo

!!! info "Skip the BMP homework"
    Turn any image into a boot logo that's the right size and format for your device.

    [Open Boot Logo Studio](../bootlogo-studio.md){ .btn }

Put a `.bmp` at `Config/bootlogo.bmp`, or upload one on Gamebit's Boot Logo page.

slot will install it on the next boot, so you'll see it on the second power-on after adding it.

slot copies the file as it is, without resizing it.

Boot logos must be a 24-bit, uncompressed 720×480 `.bmp`.

A smaller image is centred on black. A larger one, a 32-bit one or a compressed one won't show, and you'll get no logo at boot.

Delete `Config/bootlogo.bmp` to go back to the slot logo.
