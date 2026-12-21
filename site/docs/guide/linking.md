# Linking Up

Two devices running slot can link up like two Game Boys with a cable between them. Battle, race in Mario Kart, or trade Pokémon in the GBA games on gpSP.

There's no cable. One device runs its own Wi-Fi network and the other joins it, so you don't need to be connected to Wi-Fi. Link play does not work over the internet and adding this feature is not planned.

## Linking

1. Both players open the same game.
2. Press <kbd>SELECT</kbd> + <kbd>MENU</kbd>.
3. One player picks Host, the other picks Join.

The host waits 30 seconds for the joiner to show up. The game may reload once while it gets ready for the link.

To unlink, press <kbd>SELECT</kbd> + <kbd>MENU</kbd> again and pick End Link.

Closing the lid, powering off or ejecting also ends a link session.

## Which games can link

It depends on the game and the emulator.

### On mGBA

Game Boy, Game Boy Color and GBA games on mGBA link like a cable. The host sends its game over and both devices run the same thing in lockstep. That's how Mario Kart works.

Game Boy and Game Boy Color games start on Gambatte, which can't link. Switch them to mGBA first.

While you're linked like this, the joining player is playing the host's game. Your own save and resume state on the joining device are left alone, but your own game isn't there either. That means Pokémon can't trade on mGBA, and Game Boy and Game Boy Color Pokémon can't trade at all yet.

Both devices need the same BIOS setup. If one has a `gba_bios.bin` and the other doesn't, the link ends with "BIOS does not match".

### On gpSP

gpSP does the GBA link cable for Pokémon and both Advance Wars, and the wireless adapter for FireRed, LeafGreen and Emerald.

Trading Pokémon? Put the game on gpSP first with <kbd>START</kbd> on the shelf, on both devices.

Pokémon FireRed, LeafGreen and Emerald can switch between cable and wireless with <kbd>SELECT</kbd> on the link screen.

If slot says "Please switch to gpSP", the game needs the wireless adapter. Change the emulator with <kbd>START</kbd> on the shelf. See [Playing Games](playing.md).

## While you're linked

- The game keeps running behind menus. Pausing one device would freeze the other.
- Fast-forward, rewind, loading states and opening the state switcher are all disabled.
- A badge shows whether you're Hosting or Joined.
- If the other device goes quiet for 2 seconds, the link ends.

## Link messages

| Message | What happened |
| --- | --- |
| This device has no Wi-Fi | Wi-Fi hardware could not be detected. Ensure your device has Wi-Fi. |
| The radio did not come up | Wi-Fi didn't start on this device. Try again. If it keeps happening, please file an issue on GitHub with `Logs/slot.log` attached. See [Troubleshooting](troubleshooting.md) for more steps. |
| Nobody arrived | The host waited and nobody joined, or Join found no host. |
| The other player vanished | The two devices found each other, then lost each other. |
| BIOS does not match | One device has a `gba_bios.bin` and the other doesn't. The link ends. |
| Please switch to mGBA | The game is on Gambatte, which can't link. Change the emulator with <kbd>START</kbd> on the shelf. |
| Link ended | You ended the link. |
| Other player ended the link | The other device ended the link. |
| Please switch to gpSP | The game needs the wireless adapter, or only links on gpSP. |
| No link support | This game can't link on the emulator it's on. |
