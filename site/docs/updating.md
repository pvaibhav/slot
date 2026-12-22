---
hide:
  - navigation
  - toc
---

# Updating slot.

<details class="way" id="over-the-air" open markdown>
<summary>Over the Air</summary>
Make sure you are connected to Wi-Fi.

From the shelf, open the menu and pick Tools → Check for Updates.

The OTA updater for a new release of slot or BaseOS.

If updates are available, they show up as a cart.

A BaseOS update wants 20% battery or the charger plugged in. Below that, slot says "Battery is low". Press <kbd>A</kbd> to install anyway.

</details>

<details class="way" id="manual" markdown>
<summary>Manual</summary>

Update from your computer with the card in hand.

!!! warning "Updating from a version before 1.4.0?"

    Copy the new `System/` over the old one instead of deleting it, so slot can move your settings into `Config/`.

<div class="install-steps" markdown>

1.  Download the latest release
    { .step-title role="heading" aria-level="3" }

    Go fetch the [latest slot release](https://github.com/slot-cfw/slot/releases/latest) from GitHub and unzip it.

2.  Replace the `System/` folder
    { .step-title role="heading" aria-level="3" }

    Connect the card that holds slot to your computer. That is the card in `SD1` if you use a single card, or the card in `SD2` if you use two.

    Delete the `System/` folder on the card and copy the new `System/` folder from the release in its place.
    Your games, saves, save states, labels and wallpapers all live outside `System/` and are left alone.

3.  Put the card back and boot!
    { .step-title role="heading" aria-level="3" }

    I hope you continue to enjoy using slot!

</div>

</details>
