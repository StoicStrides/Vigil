# Vigil for Windows

The same clock as the phone's, for a laptop standing beside your monitor: the same eleven scenes and thirteen clocks, on a 16:10 touchscreen.

It's one program of about 50 MB with nothing else to install, built for ARM64 (Snapdragon) and for x64 (Intel and AMD). It needs Windows 11.

## Using it

- **Tap** a creature to read it, and tap again to put it back. **Swipe** it away to clear it from Windows too.
- **Hold** the clock to change it while you watch: the scene, the numbers, the battery, colours, messages and what happens at night. Drag the time anywhere, and pinch it or turn the mouse wheel to change its size. Each scene keeps its own.
- **Swipe across the dark** for the next look that you've saved, or the next scene if you haven't. A look can also put itself on at a time of day.
- **Tap the dark** for the buttons: whole messages or only names, changing the clock, set-up, and close.
- **Set-up** has who's which creature, their colour, how close they come, how fast and from which side, and everything about the screen and the battery.
- It works with a finger, a pen or a mouse. With a keyboard: the arrows read one after another, `Delete` clears, `N` hides messages, `E` changes the clock, `S` opens set-up, `1` to `0` change scene, and `Esc` goes back or closes. While you're changing the clock, `Tab` goes through the words, and the arrows and `+` and `-` move the time and change its size.

Two things from the phone aren't here: haptics, and showing your next alarm, because Windows doesn't let one app ask another's clock.

## On more than one device

**Send it**, under Your set-up, puts your scenes, clocks, colours, looks and people into one small file in Downloads, `Vigil set-up.vigil`, and shows it to you there. Drag it into an app such as [Filex](https://github.com/StoicStrides/Filex) to carry it. To use one from your phone, double-click it, or choose **Open one**. It always asks first, says when it was saved and whether you've changed things here since, and keeps a copy of what was there.

It's the phone's own format: plain text that you can read, with no messages in it. What's about one device, such as its brightness, or private, such as showing names only, stays on that device. People are matched by name, and anybody who hasn't written to this laptop yet waits under their name until they do. The time goes to the same part of the screen, which is a different shape here.

Vigil keeps a backup of everything each day that something's changed, and always one before anything replaces it. If that can't be written, nothing's replaced. The newest 20 stay with Vigil, and go if you uninstall it. If you choose a folder, it puts one a day there too, keeps the newest 30, and never touches any other file.

A file can come from anywhere, so everything in it is checked against what each setting can be, and nothing in it is ever used as the name of a file or a place.

## Privacy

Vigil can see every notification, so it can't tell anyone about them:

- There's no code in it that can go online. `ci/check.py` reads the finished program, and the build fails if it uses any part of Windows that could.
- Messages are only ever in memory. What's kept is `%LOCALAPPDATA%\Vigil\settings.txt`: your settings and saved looks, and what you've chosen for each name, with backups of it beside it. Uninstalling deletes them all. A set-up that you send has the names in it unless you leave them out.
- It's made with Microsoft's own [description of Windows](https://github.com/microsoft/windows-rs) for Rust, and [image-webp](https://github.com/image-rs/image-webp) to unpack its pictures. Anything else stops the build.

Unlike Android, Windows can't be told to keep one program offline by leaving out a permission. If you'd like it enforced as well as checked, block `Vigil.exe` for outgoing connections in Windows Firewall. It'll never notice.

## How it stays light

- **Most of the screen is true black**, so on an OLED it's switched off.
- **With only the clock on, it draws when the minute changes** and is asleep in between.
- **Everything's painted beforehand.** The graphics card only places the finished pictures.
- **It holds still when another app is in front of it** on the same screen, or the screen's off, or the laptop's locked. An app on another screen makes no difference.
- **On battery** it draws no more than 60 times a second, 30 when Windows is saving energy, and lets the screen switch off as usual.

## How it looks after the screen

The time wanders 88 units to each side and 46 up and down, on two paths that take 193 and 109 minutes, which don't line up again for a fortnight. That's under 2 units, or about two thirds of a millimetre, in a minute. The trees, the lily pads, the planet and the black hole move too, and the black hole's bright side changes over from day to day. The great moth and the black hole also sink back into the dark while nobody has written.

`Vigil.exe --wear FOLDER` draws a month of real minutes in every scene, with every clock and every battery, and adds up how much light each dot gives. 1 would be a dot that's fully lit and never off. At full brightness the hottest one is 0.13 in the black hole, 0.09 in the forest and 0.06 or less everywhere else. Of the clocks, the eclipse is the hottest at 0.14, and the rest are under 0.06.

## Building it

Actions builds and tests it on real ARM64 and x64 Windows for every push. To do it yourself, with Rust and Visual Studio's C++ tools:

    cd windows
    cargo test --lib
    cargo build --release
    python ci/check.py target/release/Vigil.exe

`cargo test` also works on Linux and a Mac, for everything that isn't about Windows itself. `Vigil.exe --shots FOLDER` saves a picture of every screen.

## The pictures

Every picture has at least one dot of its own for each of the screen's, at the largest that it's ever drawn on 2880 x 1800, reading view included. Those that the phone has at that size are its own files, in `app/src/main/assets`. The rest are painted again, larger, into `windows/assets`:

    cd windows/art
    python3 audit.py        # how large everything is ever drawn, measured by the app itself; the tests do this too
    python3 sharper.py ...  # numbers, planets, spacecraft, the black hole, lily pads, animals' bodies
    sh storms.sh            # the storms and the great moth
    python3 tall_wood.py    # the trees
    python3 gaps.py         # where the gaps between them are, for src/swim.rs

With the laptop stood upright, the trees and the storms are brought closer to fill the height, and then they're a little softer.
