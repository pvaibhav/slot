# Linking Up

Two devices running slot can link up like two Game Boys with a cable between them. Battle, race in Mario Kart, or trade Pokémon in the GBA games on gpSP.

One device runs its own Wi-Fi network and the other joins it.

Link play does not work over the internet and adding this feature is not planned.

## Linking

1. Both players open the same game.
2. Press <kbd>SELECT</kbd> + <kbd>MENU</kbd>.
3. One player picks Host, the other picks Join.

The host waits 30 seconds for the joiner to show up. The game may reload once while it gets ready for the link.

To unlink, press <kbd>SELECT</kbd> + <kbd>MENU</kbd> again and pick End Link.

Closing the lid, powering off or ejecting also ends a link session.

## Which games can link?

It depends on the game and the emulator.

### On mGBA

Game Boy, Game Boy Color and GBA games on mGBA link like a cable. The host sends its game over and both devices run the same thing in lockstep.

Both devices need the same BIOS setup. If one has a `gba_bios.bin` and the other doesn't, the link ends with "BIOS does not match".

### On gpSP

gpSP does the GBA link cable for Pokémon and both Advance Wars, and the wireless adapter for the games that use it, like FireRed, LeafGreen and Emerald.

Trading Pokémon? Put the game on gpSP first with <kbd>START</kbd> on the shelf, on both devices.

Pokémon FireRed, LeafGreen and Emerald can switch between cable and wireless with <kbd>SELECT</kbd> on the link screen.

If slot says "Please switch to gpSP", the game needs the wireless adapter. Change the emulator with <kbd>START</kbd> on the shelf. See [Playing Games](playing.md).

## While you're linked

- The game keeps running behind menus. Pausing one device would freeze the other.
- Fast-forward, rewind, loading states and opening the state switcher are all disabled.
- The Screenshots and Guide rows are hidden from the in-game menu, and the Guide shortcut is disabled.
- A badge shows whether you're Hosting or Joined.
