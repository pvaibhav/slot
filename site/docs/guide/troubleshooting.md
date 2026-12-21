# Troubleshooting

## A game is missing from the shelf

- Is it unzipped? slot doesn't read `.zip` or `.7z`.
- Is it right in its `Games/` folder, not in a nested directory, with the right extension? See [Storage Reference](storage.md#games).
- Did slot boot since you added it? Restart from Settings → About.

## My save / save state is missing

You probably renamed the game, or switched it to another emulator. See [Names matter](storage.md#names-matter) and [States and cores](save-states.md#states-and-cores).

## The Read-Only Red Alarm

The red alarm means slot couldn't write to your SD card. 

Your progress isn't being saved while it's up.

| It says | Do this |
| --- | --- |
| Can't write to SD card | Something went wrong with the card. |
| Press SELECT + START to repair | slot can try to fix it. It checks the card and restarts. If this fails try plugging it into your computer and use the repair function. |
| Charge the battery to repair | The repair needs 20% battery, or the charger plugged in. |

If it keeps coming back, the card might be on its way out and you should back up your `Saves/` and `States/` while you can.

## A label didn't change

slot spots a new label with the same name and redraws it. If it still looks wrong, check the name matches the game exactly and restart.
