<div align="center">

<img align="top" src=".github/resources/hero.webp" width="100%" alt="slot. A bespoke, Game Boy-centric frontend for the Anbernic RG SP."><br><a href="https://github.com/slot-cfw/slot/releases/latest"><img align="top" src="https://badges.slot-cfw.fyi/release.svg" width="20.7142%" alt="Download"></a><a href="https://slot-cfw.fyi"><img align="top" src=".github/resources/badges/guide.svg" width="19.5238%" alt="Guide"></a><a href="https://discord.gg/NYRWsSuPUu"><img align="top" src=".github/resources/badges/discord.svg" width="19.5238%" alt="Discord"></a><a href="https://github.com/slot-cfw/slot/stargazers"><img align="top" src="https://badges.slot-cfw.fyi/stars.svg" width="19.5238%" alt="Stars"></a><a href="https://github.com/slot-cfw/slot/releases"><img align="top" src="https://badges.slot-cfw.fyi/downloads.svg" width="20.7142%" alt="Downloads"></a>

</div>

---

# What is slot?

A bespoke, Game Boy-centric frontend for the Anbernic RG SP.

Has support for GBA, GBC, and GB titles only.

---

# What does it look like?

<p align="center">
<img src=".github/resources/screenshots/carousel.gif" width="48%" alt="Scrolling the cart carousel across the Game Boy Advance, Game Boy and Game Boy Color shelves">
<img src=".github/resources/screenshots/core-picker.gif" width="48%" alt="Flipping a cart to its circuit board to choose mGBA or gpSP">
</p>

<p align="center">
<img src=".github/resources/screenshots/link.gif" width="96.5%" alt="Two SPs racing in Mario Kart over the emulated link">
</p>

---

# Supported Devices

| Device                |
|-----------------------|
| Anbernic RG SP        |
| Anbernic RG 34XX      |
| Anbernic RG 34XXSP    |

## But I have a non-3:2 device!

Use version `v1.16.0` or find a fork.

I'm returning back to slot's roots and will only be supporting 3:2 devices going forward.

---

# Can I fork slot?

Totally! slot is built on the shoulders of giants.

mGBA, gpSP, and Gambatte are long-standing projects that enabled me to make this stupid little frontend.

In that same spirit, go transform slot into the software you want it to be!

## Can I call my fork slot?

I'm comfortable sharing the slot name with projects where the following is true:

- The project only supports the Game Boy family of systems.
- The project has feature parity with a tagged slot release. Exceptions are granted for changes that are dictated by hardware constraints (e.g. memory, no lid, available buttons, screen aspect ratio / resolution etc.).
- The project doesn't suggest it's an official release or affiliated with the original project.

Basically, if it's the same exact slot experience just ported to another device, I'm comfortable sharing the name.

If you want to add additional systems or add / remove features, I ask that you use a different name.

Believe in your fork's identity as much as you believe in the features added.

## Do you endorse any forks?

I do! FrankieT19 made an [awesome port of slot](https://github.com/FrankieT19/slot-advance) that runs on EZ-Flash Omega carts for the OG GBA.

I'm happy to share the name in this instance since it only supports the Game Boy family of systems and the changes made are due to hardware constraints. I'm still baffled to see slot running on original hardware!

---

# AI Disclosure

The Rust frontend, and the SVGs on [slot-cfw.fyi](https://slot-cfw.fyi), were put together by Claude.
I reviewed everything that was produced. All documentation is 100% free-range, meatbag prose.

My goal with this project was to recreate the feeling of playing my GBA SP in the back seat as a kid,
but with a few modern creature comforts.

Nothing about this project is exciting or groundbreaking from a technological perspective, and as a
result, I delegated the glue code. mGBA, gpSP, and Gambatte have been around forever and are the true stars of
this show. The incredible skeuomorphic art is the work of [Markus](https://github.com/MarkusMaribu), an
artist who saw the bare-bones version and offered to dress it up.

I understand if my use of AI is a dealbreaker for you. Just know it's the least interesting part of
what's here.

Figured I should share the end result of all the wasted water. ✌🏻

---

# Spread Joy!

I've spent a lot of time building slot.

If you enjoy using it and feel inclined to pay it forward, go do something nice for someone! ❤️
