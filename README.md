# SkyClock

SkyClock is a desktop game that teaches children to read an analog clock. The scenery and music follow the time on the dial. A sunrise or a light in a cottage window can help a child tell 6 AM from 6 PM.

Play the web version (WebGPU) directly in your browser: https://zxwild.github.io/skyclock/

![Alpine Mountains at 10:10 in the morning, with the answer wheels and time-of-day buttons](docs/screenshots/alpine-morning.png)

## How to play

1. Wait for the hands to stop. Read the short hour hand first, then the long minute hand.
2. Scroll or drag each wheel, or use **+** and **−**. In 12-hour mode, choose **Night & Morning** for AM or **Day & Evening** for PM on every turn.
3. Press **Answer**. If the button is gray, tapping it highlights the missing choice without counting an attempt. If you miss, compare the hands with the correct time and part of the day, then press **Next**.

Across **20 adaptive stages**, children practice 12-hour and 24-hour time, from whole hours with color hints to reading seconds on an unnumbered dial. Select the avatar to manage profiles. Each player’s progress and statistics are saved locally. Tap the padlock beside **Edit** to freeze that player’s level. Scores still count. Tap again to resume automatic and manual level changes.

Turn on **Settings → Interface → Hints** to see a translucent bubble with a **?** beside each hand whose number is missing from the dial. Tap a bubble to reveal that value. The number stays lit until the end of the round. Hints are off by default and the choice is shared across profiles.

Under **Settings → Interface**, choose a world or adjust the clock size during answers (50–120%) or the panel width (20–50% in 5-point steps, 40% by default). Set **Clock spin duration** to 4–10 seconds (default 6) to change how long you can watch the sky as the hands slow down. These settings apply to all profiles. Scroll with the mouse wheel, drag the list or drag the scrollbar to reach more controls. The layout adapts to windows from 800×600 to 3440×1440, including HiDPI displays.

In a browser, open **Settings → Graphics → Resolution** to choose Maximum (100%), High (90%), Medium (80%), Low (70%) or Minimum (60%). Try Medium on a high-resolution tablet if animations stutter. The change applies immediately to the whole game and is saved for all profiles in that browser.

SkyClock starts in English by default. Open **Settings → General** to manage profiles, check progress or switch to Russian, Spanish, German, French, Simplified Chinese or Japanese. The game remembers your choice.

## 13 worlds

Each question changes the world and the part of the day. Night starts at midnight, morning at 6 AM, day at noon and evening at 6 PM.

| Golden Desert at sunrise | Sky Harbor in the afternoon |
| :---: | :---: |
| ![A clock above a palm oasis at 6:15 AM](docs/screenshots/desert-sunrise.png) | ![Balloons and floating islands at 2:40 PM](docs/screenshots/harbor-afternoon.png) |
| **Alpine Mountains at sunset** | **Sky Harbor at night** |
| ![A mountain chalet and lake at 6:20 PM](docs/screenshots/alpine-sunset.png) | ![Sky Harbor under the stars at 10:10 PM](docs/screenshots/harbor-night.png) |

The other ten worlds are Fairy Forest, Mayan Jungle, Aquarium View, Medieval Castle, North Pole, Sunny Beach, Railway Viaduct, Japanese Garden, Cozy Farm and Futuristic Spaceport.

## Build and run

SkyClock uses **Rust 2024** and **Bevy 0.20**. Install [Git](https://git-scm.com/downloads) and the prerequisites for your OS, then install stable Rust **1.97.1 or newer** with [rustup](https://rustup.rs/). If you already use rustup, run `rustup update stable`.

### Linux

Install a Vulkan driver for your GPU (for example, `mesa-vulkan-drivers` for supported Intel and AMD GPUs on Debian or Ubuntu) and the packages for your distribution.

**Debian / Ubuntu**

```sh
sudo apt update
sudo apt install build-essential pkg-config libasound2-dev libudev-dev libfontconfig-dev \
  libx11-dev libxkbcommon-x11-0 libxkbcommon-dev libwayland-dev libvulkan1
```

**Fedora / RHEL**

```sh
sudo dnf install gcc-c++ pkgconf-pkg-config alsa-lib-devel systemd-devel fontconfig-devel \
  libX11-devel libxkbcommon-x11 libxkbcommon-devel wayland-devel vulkan-loader
```

**Arch Linux**

```sh
sudo pacman -S --needed base-devel pkgconf alsa-lib systemd fontconfig libx11 libxcursor \
  libxrandr libxi libxkbcommon libxkbcommon-x11 wayland vulkan-icd-loader
```

### Windows 10 / 11

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**, including MSVC and the Windows SDK. Choose the **MSVC** toolchain in rustup. Graphics require DirectX 12 or Vulkan.

### macOS

On Apple silicon or Intel Macs with Metal support, run `xcode-select --install` to install the Xcode Command Line Tools.

### Web (WebGPU)

Requires a browser with WebGPU support (current Chrome, Edge, Safari or Android 12+ tablets). Install the WebAssembly target and [Trunk](https://trunkrs.dev/):

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve --config web/Trunk.toml
```

Open `http://127.0.0.1:8080` in your browser and tap **Start** to unlock Web Audio. For an Android tablet over USB debugging, forward the port with `adb reverse tcp:8080 tcp:8080` and open `http://localhost:8080` (WebGPU and `AudioWorklet` require a secure context). To produce an optimized static bundle in `web/dist/`, run `trunk build --release --cargo-profile wasm-release --config web/Trunk.toml`.

### All platforms

Run these commands in a terminal or PowerShell.

```sh
git clone https://github.com/zxwild/skyclock.git
cd skyclock
cargo run --locked --release -p clock-app
```

The English window title is **Sunny Clock**. To build without launching, use `cargo build --locked --release -p clock-app`. The executable is `target/release/clock-app` (`clock-app.exe` on Windows). It includes default settings and translations.

## Local files

To customize the game, copy [the default configuration](config/default_config.toml) to the settings folder as `game_config.toml`. The game saves profiles in `profiles.json`.

| OS | Profiles folder | Settings folder |
| --- | --- | --- |
| Linux | `~/.local/share/clockgame/` | `~/.config/clockgame/` |
| Windows | `%LOCALAPPDATA%\clockgame\ClockGame\data\` | `%APPDATA%\clockgame\ClockGame\config\` |
| macOS | `~/Library/Application Support/org.clockgame.ClockGame/` | Same as profiles |

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

The developer guides cover [architecture](docs/ARCHITECTURE.md), [adding worlds](docs/ADDING_SCENES.md) and [localization](docs/LOCALIZATION.md).

[MIT License](LICENSE)
