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

You can print a new label (requires Wi-Fi) and change the shell color and finish. Game Boy and Game Boy Color carts also have a Shape row: Automatic, Notched or Rounded. A Label Color row shows when the label is a logo or text.

## Wallpapers

Drop a `.png` into `Wallpapers/` and pick it under Wallpaper in Settings → General.

Random picks one of the `.png` files in `Wallpapers/` at boot, including `Slot.png` and `Slot Blur.png` unless you've deleted them. With none in `Wallpapers/`, the shelf stays plain.

Per Shelf allows you to have a different wallpaper per shelf.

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
like `Wallpapers/Collections/Puzzlers.png`.

If your wallpaper is too bright, the Wallpaper Tint setting can darken it a bit to make everything easier to read.

## Overlays

An overlay is an image drawn over every game of a system. Use one for a frame, a pixel grid or a screen texture.

Solid pixels cover the game like a frame, see-through pixels let the game show, and half see-through pixels tint it.

Add one `.png` per system to `Overlays/`: `GBA.png`, `GB.png` or `GBC.png`. GBA Video uses `GBA.png`.

Game Boy and Game Boy Color games use slot's bundled frame when there is no file.

## Boot logo

!!! info "Skip the BMP homework"
    Turn any image into a boot logo that's the right size and format for your device.

    [Open Boot Logo Studio](../bootlogo-studio.md){ .btn }

Put a `.bmp` at `Config/bootlogo.bmp`, or upload one on Gamebit's Boot Logo page.

slot will install it on the next boot, meaning you'll see it on subsequent boots.

slot copies the file as it is, without resizing it.

Boot logos must be a 24-bit, uncompressed 720×480 `.bmp`.

Delete `Config/bootlogo.bmp` to go back to the slot logo.
