# Vigil

A desk clock for a phone standing sideways on a wireless charger, with your notifications living in the dark around it.

Everyone who writes to you becomes something that's always the same for them: an anglerfish, a lost probe, a pair of eyes between the trees. They cross the screen slowly, leave one side and come back on the other. Tap one to read what they said. Swipe it away to clear it.

| Scene | What's there |
| --- | --- |
| Ocean | Jellyfish, humpback whale, anglerfish, sea turtle, manta ray, giant squid |
| Deep space | Astronaut, derelict station, ringed planet, lost probe, comet, far galaxy |
| Planetrise | The same, above the edge of a planet at night |
| Event horizon | The same, around a black hole |
| Forest | Fox, eagle owl, wolf, lynx, stag, and something else, between the trees by moonlight. You only see their eyes, and the bark that they light up |
| Moths | Death's-head, luna, tiger, emperor, hawk and atlas moths. The time is the lamp they've come to, and the nearer they are to it the more you see |
| Great moth | One enormous moth. Every message is another eye that opens on its wings |
| Koi | Kohaku, tancho, ogon, showa, asagi and sanke in black water, under lily pads |
| Koi, up close | The same water, too dark to see them: only their markings go by |
| Storm | Something very large in the clouds, that you only see when there's lightning: leviathan, wraith, wyrm, crown, strider or antler |
| Storm at sea | The same six, over the water |

## Making it yours

Hold your finger on the clock and everything about it can be changed while you watch: thirteen kinds of clock, eleven ways to show the battery, how the minute changes, the colours of the time, the names and the messages, and what each scene does. Drag the time to move it and pinch to size it. Every scene remembers its own. Whole set-ups can be saved as looks, swiped between, or put on at a time of day. Everyone who writes to you can have their own creature, colour, distance, speed, side and buzz.

## On more than one device

**Send it**, under Your set-up, puts your scenes, clocks, colours, looks and people into one small `.vigil` file for another app, such as [Filex](https://github.com/StoicStrides/Filex), to carry. Opening it on the other device asks first, and keeps a copy of what was there. It's plain text that you can read, it never has any messages in it, and Vigil still can't connect to anything itself. What's about one device, such as its brightness, or private, such as showing names only, stays on that device.

Vigil keeps a backup of the whole set-up each day that something's changed, and before anything replaces it. The newest 20 stay inside the app. If you choose a folder, it puts one a day there too, which survives uninstalling.

## Privacy

Vigil can see every notification, so it can't tell anyone about them:

- It has no internet permission, so Android won't let it connect to anything.
- Messages are only ever in memory. What's kept is your settings, and which creature belongs to which name.
- It uses no libraries besides Kotlin's own.

`gradle/privacy.gradle.kts` checks all of this, and the build fails if it stops being true.

It asks for two permissions: `VIBRATE`, for haptics, and `SYSTEM_ALERT_WINDOW`, which Android requires before an app may open itself on the charger. The second does nothing unless you turn that setting on.

## How it stays light

- **The background is pure black**, so on an OLED screen most of the pixels are switched off.
- **Nothing stays lit in one place.** The time wanders slowly from side to side and up and down, along with the planet, the black hole and the trees, so the screen wears evenly. Over a simulated month of the clock, that cut the most-used spot's light by more than half compared with the smaller movement it had before. You choose how far it all goes, from just enough to clear its own pixels to all over the screen.
- **It settles instead of stopping.** When there's nobody there, the sea goes calm and the light on the charging line fades before the screen rests, or you can have them carry on.
- **The dark is smooth.** A screen has only 256 steps from black to white, so light that's fading is worked out exactly and then scattered by less than one step, and pictures of storms keep most of their detail in the shadows.
- **The time is always in front.** Everybody passes behind the numbers, names included, and forest names go behind the same trees as the eyes they belong to.
- **With only the clock on, it draws once a minute** and asks the screen for its slowest rate. It runs at the screen's fastest rate while something is moving or being touched.
- **Lightning is soft.** Each flash is two slow swells with a few dark seconds after it, and never a strobe. In between, the storm isn't drawn at all.
- **The hard work is done beforehand.** Everything is rendered on a computer by the tools in `tools/art`, which can take minutes for one picture: skin and shells lit from six directions, fur drawn hair by hair, light traced around a black hole (so that its gas can then really go round), storm clouds lit from inside through every layer in front, and a wood grown from a hundred thousand twigs and leaves. The phone only has to bend, mix and place the finished pictures.

## Building it

    ./gradlew :app:testReleaseUnitTest
    ./gradlew :app:assembleRelease

To sign it with your own key, set `VIGIL_KEYSTORE` to the key's path and `VIGIL_KEYSTORE_PASSWORD` to its password. `VIGIL_BUILD` is the version number, which has to go up each time. The key must never be put in this repository.

The pictures are already in `app/src/main/assets`. To make them again you need Python with NumPy, OpenCV, Pillow and Playwright, a C compiler, and some patience:

    cd tools/art
    python3 relief.py            # the sea
    python3 worlds.py            # space
    python3 forest.py            # the animals
    python3 bodies.py
    python3 wood.py              # the trees that they live between
    python3 digits.py            # the clock's numbers
    sh wild/make.sh              # the moths, the koi and the storms

## Licences

The typefaces are [Saira](https://fonts.google.com/specimen/Saira) and [Cormorant Garamond](https://fonts.google.com/specimen/Cormorant+Garamond), both under the SIL Open Font License in `licences`.
