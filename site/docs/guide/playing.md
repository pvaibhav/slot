# Playing Games

## Inserting a cart

Tap <kbd>A</kbd> on a cart to insert it. If you've played it before, you pick up right where you left off.

Hold <kbd>A</kbd> to start the game fresh. The game will launch without autoloading your save state.

To restart a game while you're playing it, bind Reset Game in [Shortcuts](controls.md). Pressed it by mistake? Open the menu and select `Undo Reset` within 30 seconds.

## Ejecting

Hold <kbd>MENU</kbd> to eject the cart and go back to the shelf. 

slot creates a save state on the way out.

## The in-game menu

Tap <kbd>MENU</kbd> while playing. The game pauses behind it.

| Row | Does |
| --- | --- |
| Resume | Back to the game |
| States | Opens the [save state switcher](save-states.md) |
| Undo Save, Undo Load, Undo Reset | Shown for 30 seconds after you save, load or reset |
| Screenshots | Opens the [screenshot gallery](screenshots-and-guides.md#screenshots) |
| Guide | Opens the game's [guide](screenshots-and-guides.md#game-guides), if it has one |
| Exit Game | Ejects the cart. Hidden when the card holds only one game |

## The screen

GBA games fill the screen with an LCD shader, derived from Gigaherz's LCD3x. Game Boy and Game Boy Color games sit in the middle of slot's own frame with the Simpletex shader. None of this is a setting.

### Color correction

The original screens were dim and washed out, and developers took this into account while making their games. Color
correction pulls the colors back toward what you'd have seen on original hardware. It's off by default.

<kbd>SELECT</kbd> + <kbd>Y</kbd> toggles it in game.

### Game Boy palettes

Original Game Boy games can be shown in other colors. <kbd>SELECT</kbd> + <kbd>L2</kbd> / <kbd>R2</kbd> step through them while you play:

- **Auto** colors old games the way a Game Boy Color would.
- **Grayscale**, **DMG Green**, **GB Pocket** and **GB Light** for the classics.
- The 12 Game Boy Color presets and 32 Super Game Boy palettes.

Palettes only apply to original Game Boy games.

### Stretching

Just like the OG, <kbd>L1</kbd> stretches Game Boy and Game Boy Color games to the edges of the screen. <kbd>R1</kbd> puts them
back. slot remembers your pick per game.

The frame is hidden while a game is stretched.

### Overlays

An overlay is an image drawn over every game of a system, and slot does not ship with any. See [Customization](customizing.md#overlays) for how to make and add them.

### Brightness and blue light

See [Controls](controls.md). Blue light warms the picture up for playing in the dark. Every brightness step keeps the backlight on, so the lowest one
is still readable in the dark.

## Picking an emulator

GBA games can use [mGBA](https://mgba.io) or [gpSP](https://github.com/libretro/gpsp). Game Boy and Game Boy Color games can use [Gambatte](https://github.com/libretro/gambatte-libretro) or mGBA. Gambatte is the default on new cards.

On the shelf, press <kbd>START</kbd> on a GBA, GBC or GB cart. It opens to show the circuit board with a chip in one of two sockets. <kbd>Left</kbd> puts it on mGBA, <kbd>Right</kbd> on gpSP or gambatte (GB/C Only). <kbd>A</kbd> saves your choice, <kbd>B</kbd> backs out.

slot remembers the choice per game.

Which should you use?

- mGBA is more accurate but at the expense of using more resources.
- gpSP is faster but less accurate. It's also the one that does the wireless adapter for Pokémon trading. See [Linking Up](linking.md).
- gambatte is extremely popular and accurate for GB/C. Link play is currently not supported in gambatte.

!!! warning "Save states belong to a core"

    If you switch cores, you won't be able to use your existing save states. They will be avaliable when you switch back. 
    
    Your battery save is shared, so in-game saves carry over.

## Rumble

Games with a rumble pak rumble.

Pokémon Pinball: Ruby & Sapphire still needs rumble turned on in the game's own options.

## Solar sensor

On OG hardware, the Boktai games have a light sensor built into the cart. 

mGBA emulates this hardware. By default, slot sets the value based on the clock. The sun comes up at 6 AM, is strongest at noon and is gone by 6 PM.

To manually pick the sun level yourself, bind Sunlight Up and Sunlight Down in [Shortcuts](controls.md). Your manual adjustment will only persist for that session.

!!! important "gpSP does not have solar sensor support"

    Be sure to run the Boktai games with the mGBA core.

## BIOS

slot doesn't need any BIOS files. If you have your own, drop them into `BIOS/` and you'll get the real boot animation
when a game starts.

- `gba_bios.bin`
- `gbc_bios.bin`
- `gb_bios.bin`

If you link with mGBA, both devices need the same BIOS setup. See [Linking Up](linking.md).
