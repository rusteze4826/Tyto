# Tyto

Keeps your graphics card's memory for games, on any gaming laptop with Windows. Named after the genus of the barn owl.

**[Download Tyto-Setup.exe](https://github.com/rusteze4826/Tyto/releases/latest/download/Tyto-Setup.exe)** &nbsp;·&nbsp; only want the music light? See [Tyto Visualizer](https://github.com/rusteze4826/Tyto-Visualizer).

## What it does

- **Frees video memory.** On many laptops, apps like browsers and chat sit in the memory of the graphics card. Tyto starts
  them on the chip in the processor and leaves the card to games and 3D programs. You can choose for each app. With a monitor
  plugged into the card this still works, but Windows itself keeps some of the memory. If the graphics switch (MUX) leaves only
  the card on, apps have nowhere else to go, and Tyto says so.
- **Game mode and recordings.** While a game runs, other apps step back. Clocks, heat and power are recorded, so you can
  compare your laptop's power modes with real numbers.
- **Windows options with proof.** Each one says what it does, what it gains and what it costs, and each can be put back.
- **A look at your laptop.** Chips, memory modules and refresh rate, with a hint when speed lies idle, such as a single memory
  module or a screen that does not run at its best rate.
- **File wheel.** Hold the pointer at the left edge for your favourites, what you used last, all files by kind and your apps, each with its name beside it. Right-click pins a favourite, the mouse wheel or a drag turns it, and the middle button lets your desktop icons fly out.
- **Music light.** Listens to the song and picks one of 370 scenes that suits it. Outdoors the light
  moves from mist over day and dusk to night while you watch. Choose Normal, Games, Anime or all of them mixed. It follows whatever hits hardest, be it
  the bass, the snare or the voice, holds its breath before a drop, and changes land on the beat. It rests while the sound comes
  from another device.
- **Lyrics, two ways.** If you want them, the words of a song are written into the scene like a music video, or the player grows
  into a panel at the top right that shows them line by line. They follow the voice, not only the clock.
- **Up to 4K.** Scenes can be painted finer, as far as your graphics chip manages without a stutter.
- **Yours to set.** How long to hold, how long things stay, how fast scenes move and how hard the beat hits.
- **Smooth, if you want it.** One button gets the [Smooth](https://github.com/fursonek/smooth) taskbar from its own page and
  checks the file before it runs.

If something ever hangs, press **Ctrl+Alt+Shift+T**. Tyto lets go of the pointer, brings your desktop icons back and starts anew.

![Nine of the scenes](pictures/visuals.jpg)

## What it runs on

Windows 11, or Windows 10 from version 2004. Made for laptops from 2020 on with an NVIDIA GeForce card and an Intel or AMD
processor. With an AMD or Intel graphics card, the parts that use NVIDIA's driver are left out. Tyto knows where ASUS, Lenovo,
HP, Dell, Alienware, MSI, Acer, Gigabyte and Razer keep their graphics switch, and does not touch your laptop's power modes,
fans or firmware.

It has been tested for a long time on one laptop, with an RTX 30 card and a Ryzen processor. Others were simulated. If
something is off on yours, please open an issue with the text from **Copy report**.

## Install

Run the setup. It needs no administrator. The file is not signed with a paid certificate, so Windows SmartScreen may say it
does not know the publisher: **More info**, then **Run anyway**. Remove it like any other app under Settings, Apps; it offers
to put every change back first.

## Updates

Tyto asks this page once a day whether there is a newer release, never during a game. The question carries nothing about you
or your PC. A new version is only installed when its signature matches the key built into the program, and the old one comes
back if the new one does not start. You can switch this off.

## Privacy

There is no account and no telemetry. Settings stay in a `data` folder beside the program. The visualiser listens to what
your PC plays to draw it; the sound is thrown away at once and never leaves the PC.

One switch, **Go by the artist's genre too**, is off until you turn it on. Then the name of each artist you play is sent once to
[MusicBrainz](https://musicbrainz.org), a free music database, to ask for the genre. Like any website, it sees your internet
address. The question also names this program, its version and this page. The answers stay in the `data` folder and are deleted
when you switch it off.

**Lyrics** is off until you turn it on as well. Words are first looked for beside the music on your PC. If there are none, the
title, the artist and the length of the song are sent to [LRCLIB](https://lrclib.net), a free collection of lyrics. It sees your
internet address too, and the name and version of this program. What it finds stays in the `data` folder and is deleted when you
switch it off.

## Build it yourself

You need Rust with the `stable-x86_64-pc-windows-gnu` toolchain, and nothing else.

```powershell
.\build.ps1 -Test
.\build.ps1
```

The installer ends up in `out`.

## Thanks to Smooth

The glass look and the motion come from **[Smooth](https://github.com/fursonek/smooth)**, a taskbar for Windows, and Tyto
is made to sit beside it. The folder `smooth` holds three of its building blocks, used under MIT or Apache-2.0. Tyto is a
separate project and is not made or endorsed by the authors of Smooth. You do not need Smooth to use it.

## Licence

MIT, see [LICENSE](LICENSE). Names of products and companies belong to their owners, none of whom has anything to do with
this project.