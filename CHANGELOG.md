# Changelog

What changed in each version of PixelPerch, newest first: the notes of each release on GitHub. The app shows them in Settings, Data & about, What's new.

# 1.4.0 (2026-12-22)

**PixelPerch 1.4.0 is the most stable version so far.** It has more than 40 fixes, big and small, and is more lightweight: it gives memory back soon after the island closes, and does less work in the background.

## Which file do I need?
| Your PC | Setup (recommended) | Portable, without installing |
|---|---|---|
| **Windows 11 or 10**, Intel or AMD (most PCs) | [PixelPerch-Setup.exe](https://github.com/Rover1218/PixelPerch/releases/download/v1.4.0/PixelPerch-Setup.exe) | [PixelPerch-portable-x64.zip](https://github.com/Rover1218/PixelPerch/releases/download/v1.4.0/PixelPerch-portable-x64.zip) |
| **Windows on ARM** (Snapdragon) | [PixelPerch-Setup-arm64.exe](https://github.com/Rover1218/PixelPerch/releases/download/v1.4.0/PixelPerch-Setup-arm64.exe) | [PixelPerch-portable-arm64.zip](https://github.com/Rover1218/PixelPerch/releases/download/v1.4.0/PixelPerch-portable-arm64.zip) |

- **Not sure?** Take `PixelPerch-Setup.exe`. Your processor is named in Windows Settings, System, About.
- **Already have PixelPerch?** You don't need to download anything: click **Update** when it shows in the island.
- **Windows 10** needs version 2004 or later.
- **Portable:** unzip it anywhere and open `pixelperch.exe`.
- `update.json` and `update-arm64.json` are for PixelPerch's own updates, and "Source code" is for developers. You don't need them.

## New
**Windows 10 and ARM64**
- **Windows 10**, version 2004 or later, with the same setup file, and in the Microsoft Store. Windows 10 has no blur, so the glass is a see-through tint. This is the first version for it and it needs your help: [tell us what doesn't work](https://github.com/Rover1218/PixelPerch/issues). Thanks @rajaabdurrafay for trying it on a real Windows 10 PC, and @zombiek731 for a version of it (#295)
- **ARM64** (Snapdragon laptops) with a setup of its own: `PixelPerch-Setup-arm64.exe`. A first version too. Thanks for the idea and the groundwork in #289

**Island**
- **Choose what stands beside the time** on the closed island: the weekday, the date, Windows' short date, or only the time (#163)
- **Clock size**: make the closed clock up to 150% bigger, in Settings, Appearance. Thanks @Omer-Gever (#239, #62)
- **Keep the island on your other screen**, not only on the main one (#184)
- **Scrolling glides** in every list. Thanks @tanishrajh (#157)
- **Space on a folder** shows what is in it, and a click goes in. Thanks @toanvc0910 (#178)
- **Click to open** the island instead of pointing at it, and a key that opens it from any app. Thanks @Omer-Gever (#257)
- **Lyrics on the closed island**, line by line. Thanks @Omer-Gever (#256)
- **Switch between players**: when two or more have music or a video, dots in the Music tab show the next one (#261)
- **The clock can stay in fullscreen.** Thanks @MiniFullC (#246)
- **Drag the AI tab's tiles** into your own order. Thanks @MiniFullC (#266)
- **Search brings an open app forward** instead of starting it again. Thanks @MiniFullC (#250). Editors, browsers, File Explorer and Terminal open a new window; open windows are listed below the app, and **+** opens one more

**Search**
- **Paste a path** and Enter opens that file or folder. Thanks @Lawhoer (#283)
- **Windows' own tools**: Device Manager, Disk Management, Environment variables and more, also by names like regedit and services.msc (#288)
- **Ctrl+Backspace** deletes the last word, here and in every other one-line field. Thanks @marc6310 for the idea (#306)

**Dock**
- **A hidden dock slides out** for a few seconds when an app flashes for attention (#293)
- **A button for each browser profile**, even when only the browser is pinned. Thanks @toanvc0910 (#179)
- **Only open apps**: each screen's dock can show just the apps open there (#185)
- **The icons under "^" show their names** when you point at them (#177)
- **A side dock's icons can start at the top.** Thanks @ifroute (#233)
- **Docks without the tray** keep just the clock beside their apps. Thanks @JaxhLee (#213)
- **IME mode**: 中 or 英 on the dock for Chinese keyboards, and the same for Japanese and Korean (#274)
- **Back to the dock** from the tray icon's menu, after switching to Windows' taskbar. Thanks @JaxhLee (#214)
- **Your own order** for the items beside the clock, with `status_order` in the config file. Thanks @Omer-Gever (#254)

**Task Manager**
- **A tile for the NPU** on PCs that have one. Thanks @cehojac (#296)

**Quick Controls**
- **Mute one app** with the button beside its volume. Thanks @Omer-Gever (#241)

**Backup**
- **Export and Restore** in Settings, Data & about: your settings, notes, tasks and reminders in one file, for a new PC or a fresh Windows. Thanks @joseorteha for the idea (#154)

**Languages**
- **Hebrew**, written right to left. Thanks @yosef-chai (#188, #192)

## Fixed
**Dock**
- An app clicked while Start is open over a fullscreen game stays in front of it (#304)
- PixelPerch's own Settings window always has its icon (#261)
- The Show desktop line stands in the middle of its light, and turning it on turns Show desktop on
- No window stays on top of everything after Show desktop or Win+D (#194, #197)
- Windows of programs run as administrator get their button, and open again after being minimised. Thanks @casual1st (#160, #234)
- UAC prompts and other windows that only flash get their button (#205)
- Pinning an app or dragging a pin no longer makes the dock stall (#183)
- A window left off-screen comes back with one click. Thanks @June0821 (#210)
- The close button on window previews works every time. Thanks @JaxhLee (#215)
- A floating dock stays out while the pointer crosses the gap to it. Thanks @JaxhLee (#211)
- Tray icons added while Windows was starting keep up with their apps (#162, #170)
- The tray buttons' backgrounds line up. Thanks @JaxhLee (#217)
- Changing the dock's size, shape or side no longer shows Windows' taskbar for a moment. Thanks @ifroute (#232)
- A click anywhere on the dock closes an open menu (#187)
- Each keyboard language shows once. Thanks @Omer-Gever (#240, #237)
- File Explorer's and Zalo's windows join their pins. Thanks @toanvc0910 for Zalo (#171, #176)
- Start opens over fullscreen apps and windows run as administrator. Thanks @casual1st (#235, #209)
- A click on PixelPerch's own dock icon opens Settings. Thanks @Fearfull12 (#231, #223)
- Windows' Search is no longer cut off beside a dock on the side (#277)

**Island**
- **The portable copy can show notifications**: "Set up" in the Notifications tab did nothing there (#253). Update, then click it once more
- Spotify from its website, and other players that are only in the Start menu, get their button in the empty Music tab (#261)
- PixelPerch starts again by itself when the graphics driver restarts (#189)
- Muting the microphone also mutes the one used for calls. Thanks @pasqualezicchillodev (#202)
- The volume slider works with players whose sound comes from a helper program, such as Spotifast (#236)
- The time bar can be dragged only when the player allows it (#244), and players that don't report a song's length say so. Thanks @MiniFullC (#247)
- No volume popup while a voice-typing tool lowers the sound by itself. Thanks @MiniFullC (#248)
- The sound output and app volume lists scroll. Thanks @aloneangel45 (#181)
- The brightness percentage shows with several screens too (#191)
- Brightness of a second monitor no longer says "Not adjustable" (#273)
- Marking an area for a screenshot is smooth on large screens (#263)
- Long event titles are no longer cut. Thanks @joseorteha (#158)
- The mouse wheel works over the Music tab's volume. Thanks @Omer-Gever (#255)
- Clicks beside a popup reach the window behind it (#275)
- The lights on the music and shelf buttons have the right shape. Thanks @Lawhoer (#268, #270, #272)
- Notification popups show the message too, and a click goes to the app's open window (#284)
- The island's date is in the right order in Chinese, Japanese and Korean
- Settings says so when a change can't be saved (#279)
- A minimised window comes back when you click its preview. Thanks @Kozkan03 (#285)
- Calendars that couldn't be read are tried again after a minute, not half an hour (#294)
- The weather asks which place you mean when several have the same name (#294)
- The island opens again after a fullscreen app, and when the pointer comes straight back. Thanks @aloneangel45 (#182)

## Also
- A YouTube button in Settings, Data & about

## Smaller and lighter
The app is now about 2.7 MB, gives memory back soon after the island closes, and checks the tray icons with much less work.

# 1.3.0 (2026-12-16)

## New
- **Opacity slider** for the island and the dock, in Settings, Appearance (#150)
- **Windows accent colour** as an option for the island. Thanks @tanishrajh (#147, #139)
- **The closed island can hide completely** until you point at it, good for OLED screens (#136)
- **Smooth scrolling and a thin scrollbar** in the island's lists. Thanks @tanishrajh (#145)
- **The open island lights up** what the pointer is over. Thanks @tanishrajh (#135)
- **Drives are cards you can click** to open them in File Explorer (#148)
- **Jump lists in the dock's right-click menu**: recent files and an app's own tasks. Thanks @casual1st (#121)
- **Space previews more files**: any type Windows has a preview for. Thanks @toanvc0910 (#120)
- **Tray icons on every screen**, as an option. Thanks @Fearfull12 (#140)
- **Pinned browser profiles** keep their own windows on the dock (#128)

## Fixed
**Dock**
- A crash when the dock goes from edge to edge (#108)
- The hidden icons stay open while you use an icon's menu (#142)
- Steam's window joins its pin (#143)
- Window previews open all at once, and their highlight keeps up (#127)
- A maximised window left off-screen comes back (#131)
- The Search button closes Search again (#132)
- The Show desktop strip is wider and reaches the dock's end (#108)

**Island**
- With two screens, the island follows the pointer to the other one while a fullscreen app hides it. Thanks @Yetkin07 (#149)
- Screens that can't do brightness control no longer go black at every start. Thanks @Yetkin07 (#144)
- Long event titles in the calendar show in full, up to about four lines (#146)
- Files found in Search open on Windows in any language. Thanks @zoxx19 (#122)
- A preview that gets stuck no longer stays on screen (#117)

**Settings**
- Long words on switches are no longer cut. Thanks @joseorteha (#151)

## Smaller
The app is now about 2.9 MB, down from 5.2 MB in 1.2.10.

# 1.2.10 (2026-12-15)

## New
- **Notification count on the island**: click it to open your notifications, swipe one away to dismiss it (#73)
- **Wi-Fi and Bluetooth popups** when a connection comes or goes. Off at first; turn them on in Settings, Popups (#74)
- **The time beside the music** on the closed island, as an option (#57)
- **Task Manager** in the dock's right-click menu (#60)
- **The selected tab's marker slides** between the island's tabs. Thanks @LegendKaymak (#61)
- **Windows settings found by everyday words** in your own language from Search. Thanks @LegendKaymak (#100)

## Fixed
**Dock**
- The keyboard language shows at once after Win+Space, and languages with the same name can be told apart (#60)
- The sound button's tip shows the new volume straight away (#60)
- A minimised game comes back when you click it (#60)
- Apps that set their own icon show it on the dock (#63)
- Icons keep the same picture when they grow under the pointer. Thanks @toanvc0910 (#115)
- A menu's row lights up under the pointer at once. Thanks @toanvc0910 (#114)
- Opening one app no longer clears another app's unread badge. Thanks @LegendKaymak (#103)
- The Wi-Fi button no longer flickers with the network speed on. Thanks @bekirakcagoz (#68)
- A window snapped to half the screen counts as maximised (#56)
- Windows' own microphone icon leaves the dock when the dock's is switched off (#60)

**Island**
- Vietnamese, Chinese and Japanese keyboards type straight into Search and the other fields. Thanks @toanvc0910 (#113)
- Opening Quick Controls no longer makes some external monitors go black. Thanks @Fearfull12 (#107)
- The volume slider at 0% is really silent (#83)
- The Music tab's volume changes the player, not the whole system. Thanks @kanalia7355 (#72)
- Steadier song position and choice of player, and lyrics that keep time. Thanks @LegendKaymak (#82, #97, #104)
- Apple Music's artist and album are shown apart
- Better layout for Widgets and Quick Controls on every island height (#55, #57)
- The island opens in front of a taskbar at the top of the screen
- Popups show in the right place when the island shrinks. Thanks @bekirakcagoz (#69)

**The rest**
- Sums in Search: exact big numbers, no wrong answers from dividing by zero, and sums like 100/10/2 aren't taken for dates. Thanks @LegendKaymak (#59, #81, #98)
- Task Manager's GPU figure is worked out like Windows' own. Thanks @LegendKaymak (#102)
- Safer saving of settings, and Undo in notes keeps your text. Thanks @LegendKaymak (#95, #96)
- Clearer wording in many languages. Thanks @LegendKaymak (#78, #79, #80, #91, #92, #93, #94)

# 1.2.9 (2026-12-13)

## New
- **A new Settings window in the Windows 11 style** (#48): Windows' own Mica background, a plain sidebar, a card for each setting, and switches with On/Off beside them.
- **Todo tab**: write "Pay rent friday" and the task gets that day; overdue tasks turn red, done ones fold away. Thanks @zoxx19 (#51)
- **Sums in Search**: type `12*7+3` and the answer shows first; Enter copies it. Thanks @zoxx19 (#50)
- **Sound button on the dock** next to Wi-Fi: shows the level, a click opens the volume, the wheel turns it (#37)
- **Network speed on the dock**: an option to always show it, with or without the network icon (#37)
- **Flat full-width dock** with square corners, like Windows' taskbar (#37)
- **Option to hide the Start button** on the dock (#40)
- **Song title and artist on the closed island**, as an option (#47)
- **Brightness per screen**, with a chip to switch screens (#36)
- **Bluetooth**: the tile names the connected device, and the list shows its battery when Windows knows it (#36)
- Launch the followed player from the Music tab (#44), and your own assistants get a colour of their own (#45). Thanks @SonAndE14

## Fixed
- Open apps keep their place on the dock instead of changing order by themselves
- Chrome and Edge web apps get their own dock button and icon, and open as themselves (#54)
- With auto-hide on, the dock stays up while a tray icon's menu is open (#53)
- Unpinning an app from the dock or from Windows' taskbar now updates both (#38)
- Picking a keyboard language from the dock's menu switches it, and the dock follows Win+Space straight away (#37)
- The dock stays out of the way of a fullscreen game (#37)
- Apps whose program has no icon show their window's icon (#49)
- Tray icons that Explorer removes (such as Bluetooth's) leave the dock too
- The closed island's clock is never cut off in long languages (#47)
- Ctrl+A selects what is typed, and typing a search no longer speeds up the Task Manager graphs (#39)
- Control Centre's brightness card has room for its slider (#36)
- The dock shrinks back however the pointer leaves, and its highlight stays on the right icon (#37)

# 1.2.8 (2026-12-12)

New:

- **Full-width dock**: always, or only while a window is maximised (Settings, Taskbar).
- **Network and quick settings buttons on the dock**, and a **keyboard language** button that lists your languages to pick from (#21, #33).
- **Search on the dock** opens Windows' search straight away, lifted so it doesn't cover the dock.
- **Drag tray icons** on the dock, and in the ^ flyout, into the order you like (#34).
- **Start and Search bring the dock out**, even over a game (#35).
- **Volume per app** in the island's controls tab.
- **Keep room at the top for the island**, so windows don't go under it (#28).
- **Notifications show the app's own icon**, and a new option, **Pop up when Windows' banners are off**, shows them only on the island (#24).
- **The AI tab is yours to set up**: hide the assistants you don't use, add AI apps found on your PC, or paste any site or program (Settings, AI) (#27).
- **Pick the music player to follow** when several are playing (Settings, Music) (#27).
- **Find any running app** in the Task Manager panel by typing, and scroll the list with the wheel (#22).
- **The clipboard can skip an app's copies** (the ⊘ on a card), and no longer keeps the same picture twice (#22).
- **Right-click the island** for PixelPerch's menu, and the tray icon can be hidden (#20, #22; thanks, InduwaraSMPN).
- **Vietnamese** (thanks, nguyendangphiks95-web) and **Turkish** (#22, #32).
- **A portable zip** with each release, for running without installing (#31).
- **A "Mono" grey theme** and a Windows-blue Start option.
- **Support PixelPerch**: if you'd like to buy me a coffee, there's a link at the bottom of Settings. ❤️

Fixes:

- **The island hides for full-screen video** every time (#17; thanks, abrihamdemisse).
- **Clicks on the dock's apps work while Start or Search is open**, and the app comes to the front (#26).
- **Apps pinned from Start or Windows' taskbar** show up on the dock (#30).
- **Discord and other self-updating apps** stay as one button, and their pin keeps working.
- **No taskbar blink** at Windows startup with the dock on.
- **The island sits below a bar along the top of the screen**, and follows the dock when it moves to or from the top (#18).
- **The thin line keeps its own colour** unless the island takes the music's colour (#7).
- **The tray icon's menu follows PixelPerch's dark or light theme**, and tabs have the same margin below as at the sides (#22).

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. Prefer no install? Get `PixelPerch-portable-x64.zip`. **Already have it?** Click **Update** in the island. From the Microsoft Store, the update comes through the Store.

# 1.2.7 (2026-12-11)

New:

- **PixelPerch in your language:** Portuguese (Brazil), Spanish, French, German, Chinese (Simplified), Japanese, Korean, Hindi and Russian (Settings, General, Language).
- **Touch:** swipe the open island to change tabs or close it, and drag lists and Settings to scroll.
- **A new look for Settings**, with grouped cards and clearer switches.
- **The battery on the dock** opens the island's controls or Windows' quick settings, your choice (Settings, Taskbar). Windows' panel closes on a click anywhere, or on the battery again.
- **End task** in a dock app's right-click menu, when Windows' own End task setting is on (Settings, System, Advanced).
- **Right-click the dock's Start** for Windows' Win+X menu.
- **Click a notification** to open its app. Apps you mute in Windows' notification settings stay muted in PixelPerch.
- New options: **Windows go under the dock**, **Volume with the wheel** and **Line on Show desktop** (Settings, Taskbar); **Thin line while music plays** (Settings, General); **Solid when closed** (Settings, Appearance).
- **Change tabs with the wheel or touchpad**, one tab per notch.
- **The battery icon turns green while charging** (thanks, movlution).

Fixes:

- **The dock reserves its space the way Windows' taskbar does**, so snapping windows works again, and the screen no longer flickers on Alt+Tab or Win+Shift+S.
- **Full-screen games** no longer show the dock on top, and apps that draw their own title bar no longer make it bounce.
- **The previews stay open** when you move diagonally from an icon to them.
- **Tray icons of apps that were ended** go away by themselves.
- **Maximised windows** keep the dock's space after Windows changes it (#9).

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island. From the Microsoft Store, the update comes through the Store.

# 1.2.6 (2026-12-10)

New:

- **Your calendars on the island.** Follow Google Calendar, Outlook or Todoist by their secret link (Settings, Calendar, Your calendars). Read only; the link stays on your PC.
- **The island in your music's colour** while something plays (Settings, Music). The open island keeps its own colours, so text stays easy to read.
- **Larger dock icons**, 100 to 150% (Settings, Taskbar, Icon size).
- **Dock animation speed**: calm, normal or quick, and an optional **Show desktop** strip at the end of the dock.

Fixes:

- **Bluetooth lists your devices.** The page no longer stays on "Looking...": it shows your paired devices at once and which one is connected. When Windows finds nothing, it offers Windows' troubleshooter.
- **Wi-Fi** shows no error while it is off or just turned on.
- **The island opens where it is**, without jumping aside first, and its closing animation no longer looks rushed.
- **The music picture follows the track.**
- **The dock** rests at a roomier size, grows a little under the pointer, and no longer jumps when the pointer leaves or moves between a button and its previews.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island. From the Microsoft Store, the update comes through the Store.

# 1.2.5 (2026-12-09)

Fixes for the dock:

- **The highlight follows the pointer.** It could stay behind on another button, whether you moved slowly or quickly.
- **Windows' own taskbar stays away** while the dock is on. Windows sometimes brought it back, and both were there until the next click.
- **A hidden dock comes out reliably.** Push the pointer against the bottom of the screen, anywhere along it.
- **Labels are centred over their button**, not over the one beside it.
- **The battery** sits in the middle of its highlight.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island. From the Microsoft Store, the update comes through the Store.

# 1.2.4 (2026-12-08)

The same app as 1.1.3 with a new version number. Nothing else has changed.

Coming from 1.1.2 or older? You also get the fixes of [1.1.3](https://github.com/Rover1218/PixelPerch/releases/tag/v1.1.3): the Bluetooth, Wi-Fi and night light switches in Quick Controls, and notifications that are no longer read once their tab is off.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.1.3 (2026-12-08)

- **Bluetooth and Wi-Fi:** the switch on their pages in Quick Controls could jump back, and everything waited while Windows was looking for devices or networks. Both are fixed.
- **Night light:** several fast clicks now end the way the last one left it.
- **Notifications:** they are no longer read once you switch their tab off. Before, that only counted after a restart.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.1.2 (2026-12-07)

- **Icons by the clock:** on some PCs a few of them, such as Steam's or PixelPerch's own, could not be clicked after signing in to Windows. That is fixed.
- **Right click:** some older apps did not open their menu when their icon by the clock was right-clicked. They do now.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.1.1 (2026-12-07)

- **Screen time:** it now also shows how long an app ran in the background, such as Discord behind a game. Only apps you have opened in the last days are counted, and only while you are at the PC. It isn't part of the total.
- **App names:** some apps, such as NVIDIA App, showed extra letters after their name. That is fixed.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.1.0 (2026-12-07)

**Fixed**
- **Dock:** apps that hide in the tray and come back, such as Discord, sometimes stayed missing from the dock. They show again now.

**New**
- **File shelf:** drop files on the island and drag them out again somewhere else. A switch picks **Copy** (the original stays) or **Move** (like cut and paste).
- **Reminders:** type "call mum 6pm" in the Calendar tab and the island tells you at that time. Days with a reminder get a dot.
- **Notes:** a small place to write things down. They save by themselves.
- **Screen time:** how long you used each app today and over the last 7 days. It is on from the start and stays on your PC. To switch it off, open Settings, **Tabs**.
- **Colours:** ready colour sets for the island, or one made from your wallpaper.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.0.2 (2026-12-07)

- **Wallpapers:** "Photos" no longer runs into the "Daily" switch.
- **Task Manager:** a fast disk or network no longer writes over its own label.
- **Settings:** the open island can't be made so narrow that things overlap.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.0.1 (2026-12-07)

- **Quick Controls:** what your PC doesn't have, such as Wi-Fi on a desktop with a cable, now comes last, and its grey tile no longer opens an empty list.

**New here?** Download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. **Already have it?** Click **Update** in the island.

# 1.0.0 (2026-12-07)

The first release.

**PixelPerch** puts a Dynamic Island at the top of your screen: music, search, clipboard history, notifications, quick settings, weather, wallpapers, screenshots, a file converter and more. If you like, it also replaces the taskbar with a glass dock.

**To install:** download `PixelPerch-Setup.exe` below and open it. If Windows says "Windows protected your PC", click **More info**, then **Run anyway**. You need Windows 11.

`update.json` is for PixelPerch's own updater; you don't need it.
