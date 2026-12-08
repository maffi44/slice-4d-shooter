# [![Slice: 4D Shooter](https://github.com/maffi44/slice-4d-shooter/blob/main/media/slice_4d_shooter_poster.png)](https://github.com/maffi44/slice-4d-shooter)
[![AGPLv3 License](https://img.shields.io/badge/License-AGPL_v3-blue.svg)](https://opensource.org/licenses/AGPL-3.0)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-dea584.svg)](https://rust-lang.org)
[![Windows](https://img.shields.io/badge/Platform-Windows-informational)](https://windows.com)
[![Linux](https://img.shields.io/badge/Platform-Linux-informational)](https://linux.org)
[![macOS](https://img.shields.io/badge/Platform-macOS-informational)](https://apple.com)
# Slice: 4D Shooter

**Slice** is a competitive multiplayer first-person shooter that takes place in a **true four-dimensional space**. It is developed as free and open-source software under the **AGPLv3** license.
Our **goal** is to create the first **free and open-source esports shooter in 4D space**.  [**Help us create it!**](https://slice4d.info/#donate)

## Resources
*   **[Website](https://slice4d.info/)**
*   **[Trailer](https://youtu.be/yeCqfqE4ylk)**
*   **[Video Tutorial](https://youtu.be/Pl355uSTBLc)**
*   **[Download auto-update version for Windows on Itch.io](https://maffi44.itch.io/slice4d)**

## Technology Overview

**Slice: 4D Shooter** is built on a **custom game engine**, developed from scratch in **Rust**.
The project is currently in playable prototype stage. 

Up to and including commit [`f3e2128`](https://github.com/maffi44/slice-4d-shooter/commit/f3e2128) (2026-11-03), the entire codebase was written manually, without the use of large language models or AI-assisted code generation tools (the only exception is the ```tv_hash``` and ```tv_noise``` functions in ```raymarch_shader.wgsl```).
Starting with the engine refactoring that follows that commit (November 2026), the project is developed with the help of AI coding agents to speed up development: the author designs the architecture, discusses and reviews every change, and the agents implement it (see [Development with AI agents](#development-with-ai-agents)).

**Core engine features include:**
*   **4D Rendering:** Utilizes a Signed Distance Field (SDF) algorithm to render four-dimensional geometry.
*   **4D Physics:** Features a custom-built physics engine, also SDF-based, to handle movement and collisions in 4D space.
*   **Actor-based Architecture:** Each world delivers queued messages between actor tick phases. The multiplayer session processes incoming packets before players run their gameplay ticks.
*   **Destructible Environment:** Supports environment destruction using the SDF-based physics and rendering systems.
*   **Multiplayer Networking:** Implements a temporary client-based networking model for multiplayer gameplay and game state synchronization.
*   **Cross-Platform Support:** The game runs on Windows, Linux, and macOS.

## Development with AI agents

The repository keeps working instructions, current tasks and their history separate:

* **[AGENTS.md](AGENTS.md)**: working principles, repository map, verification, release restrictions and issue conventions.
* **[Engine architecture](docs/engine-architecture.md)**: the current implementation reference, with links to decision history.
* **[Issues](issues/README.md)** contains the task rules. Browse open tasks [by priority and status](issues/open-tasks.md) or [by estimated complexity](issues/open-tasks.md#by-complexity). The [closed list](issues/closed-tasks.md) records opening and closing dates and resolutions. Each task has a permanent directory, a concise main file `<slug>.md`, and a sibling `<slug>-context.md` when extended discussion is needed. A separately tracked subtask lives inside its parent directory and appears in both open indexes. Context preserves the rationale, alternatives, decisions and implementation history, and can link to earlier contexts.
* **Filenames and directories never change.** Priority, status and dates live in task metadata and the lists; closing a task moves its row from the open list to the closed list after the author's confirmation.
* **Links between tasks point to their permanent directories**, so priority changes and closure do not break them.

Read the main task first and follow relevant context links when the reasons behind a decision matter. Historical proposals are preserved as history, not silently promoted to current requirements.

## License

The project's original source code, including the client and servers, is licensed under the **GNU Affero General Public License, version 3 or later** (`AGPL-3.0-or-later`). Third-party components retain their own licenses.  
See the [`LICENSE.txt`](LICENSE.txt) file for full terms. The Windows installer includes `LICENSE.txt`, `CREDITS.md` and the bundled WinSparkle, Matchbox, Fyrox UI and Lato notices (`licenses/`).

This project incorporates third-party components under their respective licenses:

*   **WinSparkle** (located in the `dll/` directory): Copyright (c) 2009-2025 Vaclav Slavik. Licensed under the MIT license reproduced in [`dll/LICENSE.txt`](dll/LICENSE.txt). This software includes components from the OpenSSL Project.
*   **Modified `matchbox_signaling` crate**: The original work is licensed under either **MIT** or **Apache 2.0**. The modified source code, original licenses, README, and a `NOTICE` file describing the changes are located in the `matchbox_signaling_modified/` directory.
*   **Fyrox UI** is distributed under the MIT license. Its embedded Lato fonts use the SIL Open Font License 1.1. The source revision and local changes are listed in the [Fyrox UI notice](vendor/fyrox-ui/NOTICE).
*   **Audio Assets**: Various sound effects are used under **CC0 1.0**, **CC BY 3.0**, and **CC BY 4.0** licenses. A complete list with attribution is available in the [`CREDITS.md`](CREDITS.md) file.

### Original Assets and Trademark

*   **Original Art & Assets**: The project's original assets by Timofei Molokov (excluding the `media/` directory) are licensed under **Creative Commons Attribution-ShareAlike 4.0 International (CC BY-SA 4.0)**.
*   **Media Directory**: All files in the `media/` directory are **All Rights Reserved** and are the exclusive property of Timofei Molokov. They are included for demonstration only and are not covered by the AGPL-3.0 or CC BY-SA 4.0 licenses.
*   **Project Name**: The name **"Slice: 4D Shooter"** and its associated logo are trademarks and are **not covered** by the AGPL or CC BY-SA 4.0 licenses. If you create a fork of this project, please choose a unique, original name for your work.

### For a detailed breakdown of licensing and attribution, please see the full [`CREDITS.md`](CREDITS.md) file.


## Technical Requirements

The chosen method for visualizing 4D geometry (an SDF-based rendering algorithm) is demanding on the GPU. A **minimum recommended video card** for a smooth experience is an **Nvidia RTX 3060** or its equivalent.

For weaker hardware, the Slice prototype includes tools to control performance:

*   **Lower Resolution:** Press `i` to decrease the rendering resolution. Each press reduces it by 5%, which can increase framerate.
*   **Higher Resolution:** Press `O` to increase the rendering resolution by 5%.
*   **Shadows:** Press `P` to toggle shadow rendering on/off. Disabling shadows can improve performance.

Slice: 4D Shooter is in a playable prototype stage, and we have observed launch issues on some older laptops with integrated graphics and other specific hardware, particularly on Windows.

If you encounter technical problems (crashes, bugs, performance issues), please report them:
*   By creating an `issue` in our [GitHub repository](https://github.com/maffi44/slice-4d-shooter/issues).
*   Or by sending a detailed report to: **slice4d-bugs-report@pm.me**.

**Please include in your report:**
1.  A description of the error or problem.
2.  Your hardware specifications (GPU model, CPU, RAM).
3.  Your operating system version.

## Build the Game Client

[**Here you can download the game client version for Windows that is ready to install and auto-updates.**](https://maffi44.itch.io/slice4d)

### To Build the project, you need to install the **Rust Programming Language** and the **Cargo** utility. 

For unix-like operating systems:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
For Windows, you need to download `rustup-init.exe` according to [**this link**](https://rust-lang.github.io/rustup/installation/other.html).

### Build on Debian-based Linux distros

Install dependencies:

```bash
apt install build-essential pkg-config libasound2-dev
```

Build the game client:

```bash
cargo build --release --bin game-client
```

### Build on RHEL-based Linux distros

Install dependencies:

```bash
dnf install gcc make glibc-devel pkgconf-pkg-config alsa-lib-devel
```

Build the game client:

```bash
cargo build --release --bin game-client
```

### Build on macOS (Apple Silicon)

Build the game client:

```bash
cargo build --release --bin game-client --target aarch64-apple-darwin
```

### Build on Windows 10/11

Install dependencies:

```powershell
rustup target add x86_64-pc-windows-msvc
```

Build the game client:

```powershell
cargo build --release --bin game-client-without-autoupdate --target x86_64-pc-windows-msvc
```

Other client binaries: `game-client` (the released client with WinSparkle auto-update) and `game-client-with-windows-command-line` (with a console window that shows the log).

---

## Launching the game

Build output is in `target/<target>/release/`. The repository's `.cargo/config.toml` defaults to `x86_64-unknown-linux-gnu`; Windows and macOS commands above select their target explicitly.

On Linux, check the client version from the repository root:

```bash
./target/x86_64-unknown-linux-gnu/release/game-client --version
```

For the Windows build command above, run `target\x86_64-pc-windows-msvc\release\game-client-without-autoupdate.exe`; for Apple Silicon, run `target/aarch64-apple-darwin/release/game-client`. Pass the same CLI options to the chosen executable.

To build and run the simulation without a display, GPU, sound device or gamepad on Linux, use the separate console executable. On Windows or macOS add the target option from the build commands above before `--`.

```bash
cargo run --release --bin game-headless -- -l capture_the_flag_map
```

The simulation uses the same maps and ticks as the graphical client. Existing scripts that pass `--headless` or `-headless` must invoke `game-headless` directly. Building it uses the same package dependencies as the graphical clients.

If you are going to connect to the official servers, then the version of the game client **must match the version** of the **[latest release](https://github.com/maffi44/slice-4d-shooter/releases)** of the game.

Actors and devices receive a resource loader in their constructors and access it as `shared.resources` during ticks. To embed a gameplay sound, place its WAV under `src/assets/sounds/` and use `load(embedded_asset!("sounds/name.wav"), retention)` in its constructor. Cargo generates a catalog from these markers and embeds each marked path once per client binary. Instances share decoded buffers for the session. Explicit WAV and PNG requests decode shared CPU data on every host. Each cached map keeps one actor set ready for its next activation. While a destination map loads, the current world continues ticking, including in older maps with `async_load: false`.

A loaded map can create multiple independent worlds. Each owner selects a graphical view with a lazy Fyrox HUD, Direct audio, both, or simulation alone. Headless startup selects simulation alone. Scanner contacts and gameplay continue without a HUD. A graphical client uses one window and can display a child world in a widget. Audible worlds mix on the same output device and release their own loops when dropped. If the engine cannot activate a prepared map requested as the next root, it saves user settings and exits with the map name and the cause. [Engine architecture](docs/engine-architecture.md)


After launching the graphical client, GPU initialization and initial-map preparation run in the background while the window continues processing events. The window is initially blank; the splash appears once rendering is ready. Shader compilation may take some time, depending on your computer. Closing during loading hides the window immediately; the process finishes after any already-running initialization step returns. See [engine startup](docs/engine-architecture.md) for the loading sequence and remaining synchronous world activation.

If the FPS of the game client is **too low**, you can press the `i` key (each tap reduces the screen resolution by 5 percent) to lower the rendering resolution.

The executables accept the following command-line options.

*   `-b`, `--backend <vulkan|dx12|metal>` selects the graphics backend for a graphical client (default is automatic).
*   `-l`, `--level <name>` starts a specific map (default is `capture_the_flag_map`).
*   `-h`, `--help` prints the options for the chosen executable.
*   `-v`, `--version` prints the client version.

Native rendering requires Vulkan (Linux/Windows), DirectX 12 (Windows), or Metal (macOS), with a compatible GPU and driver. OpenGL is no longer supported, including automatic fallback; `-b gl` exits with an explanatory error. Asynchronous resource/pipeline loading is retained. While the window is hidden, simulation continues and the renderer periodically flushes queued GPU uploads. See [the backend decision](issues/programming/opengl-context-contention/).

If the window surface is lost during the splash or a match, the client attempts to restore the picture in the same window. The match continues during recovery. If the replacement fails or the GPU device is lost, the client reports the error and exits. See [surface recovery](issues/programming/lost-render-surface/).

The client builds only native graphics backends. Passing `-b webgpu` prints the supported native choices and exits.

Both `-l` and in-game transitions prefer local map JSON over the bundled map of the same name. For example, launch `-l capture_the_flag_map` with a `capture_the_flag_map.json` in the working directory to try a local override. A broken override reports its file path. The [architecture reference](docs/engine-architecture.md#levels--assets) lists the remaining search locations.

The client bundles one supported level, `capture_the_flag_map`. Earlier level files are preserved under `src/assets/maps/old_maps_archive/`. Local maps using the CTF player or settings controller need `"input_profile": "input/ctf"` at the map root. Maps can define their own actions and bindings. [World input](docs/engine-architecture.md#world-input)

`J`/`K` lower/raise mouse sensitivity, and `N`/`M` lower/raise volume. A tap changes one step, holding the key changes continuously, and releasing saves the setting. CTF captures the cursor when its fullscreen window gains focus, including when you return after Alt+Tab. `Enter` or a left click requests capture again. `Esc` exits.

Your settings (mouse sensitivity, volume, render resolution, shadows, target render frame rate) are saved in `user_settings.json` in the platform config directory (`~/.config/slice4d/` on Linux, `%APPDATA%\Slice4D\` on Windows, `~/Library/Application Support/Slice4D/` on macOS), or next to the executable if a `user_settings.json` is placed there.

Settings load asynchronously. Changes are written in order by a background task; normal shutdown waits for pending settings writes.

If you want to play online on your own servers, create a `connection_settings.json` file next to the game client executable and enter the address and port of your matchmaking server in the `matchmaking_server_url` field:

```json
{
    "matchmaking_server_url" : "ws://8.8.8.8:45123/",

    "ice_servers" : [],

    "turn_server_username" : "",
    "turn_server_credential" : ""
}
```

**The `connection_settings.json` file is not required for single-player mode or for playing on the official Slice: 4D Shooter servers** (the official connection settings are built into the client).

The client and both servers share the Alkahest message definitions in [net_protocol](net_protocol/src/lib.rs). The client requests a match over WebSocket. Each game server runs its own Matchbox 0.15 signaling service, and the client and game server exchange gameplay packets over WebRTC.

Press `G` to request an online connection (the current HUD still incorrectly says `P`). Connection attempts have timeouts and a limited retry count.

The address `8.8.8.8` must be replaced with the hosting address of your server.

---

## Hosting your own servers

#### While on the game node, follow these steps:

#### 1) Clone the repository:

```bash
git clone https://github.com/maffi44/slice-4d-shooter.git
cd slice-4d-shooter
```

#### 2) Install dependencies:

For RHEL-based Linux distros

```bash
dnf install gcc make glibc-devel pkgconf-pkg-config alsa-lib-devel
```

For Debian-based Linux distros

```bash
apt install build-essential pkg-config libasound2-dev
```

#### 3) Compile matchmaking server

```bash
cargo build --release -p matchmaking_server
```

#### 4) Compile game server

```bash
cargo build --release -p game_server
```

Matchmaking server and game server **must** be located in the same directory.

#### 5) Create the matchmaking-server-config.json configuration file for the matchmaking server

Go to the directory where matchmaking_server is located.

```bash
cd target/x86_64-unknown-linux-gnu/release
```

Create a `matchmaking-server-config.json` file.

```json
{
  "current_game_version": "0.5.10",
  "matchmaking_server_ip": "8.8.8.8",
  "matchmaking_server_port_for_clients": 45123,
  "matchmaking_server_port_for_servers": 45124,
  "clients_connecting_via_proxy_server": false,
  "proxy_server_ip": "8.8.8.8",
  "proxy_server_port": 45122,
  "game_servers_public_ip": "8.8.8.8",
  "game_servers_min_port_for_signaling_servers": 45125,
  "game_servers_max_port_for_signaling_servers": 46125,
  "game_servers_min_port_for_tcp_listener": 45125,
  "game_servers_max_port_for_tcp_listener": 46125,
  "game_servers_ice_config": {
    "urls": [
      "stun:stun.l.google.com:19302",
      "stun:stun1.l.google.com:19302"
    ],
    "username": "homeo",
    "credential": "homeo"
  },
  "max_game_sessions": 10,
  "max_players_per_game_session": 6
}
```

The address `8.8.8.8` **needs to be replaced** with your hosting address. Set `current_game_version` to the client product version from the root `Cargo.toml` (or `game-client --version`); the example must be updated when that version changes. The server crates have separate package versions.

---

### Configuration fields explained

The table below describes the purpose of each field in the `matchmaking-server-config.json` file:

| Field                                        | Description                                                                                                                                                         |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `current_game_version`                       | The current game version that clients must match to connect.                                                                                                         |
| `matchmaking_server_ip`                      | The **external IPv4 address** of the matchmaking server. Clients and game servers will connect to this IP.                                                          |
| `matchmaking_server_port_for_clients`        | Port used by **clients** to connect to the matchmaking server.                                                                                                      |
| `matchmaking_server_port_for_servers`        | Port used by **game servers** to connect to the matchmaking server.                                                                                                 |
| `clients_connecting_via_proxy_server`        | Whether a **proxy server** is used between clients and game servers. Set to `true` if clients connect via a proxy. The default value is `false`.                                                 |
| `proxy_server_ip`                            | IP address of the proxy server (used only if `clients_connecting_via_proxy_server` is `true`).                                                                      |
| `proxy_server_port`                          | Port on which the proxy server listens (used only if proxy is enabled).                                                                                             |
| `game_servers_public_ip`                      | Public IP address of the game servers. Currently, this should be the **same as** `matchmaking_server_ip` since multi-node game server hosting is not yet supported. |
| `game_servers_min_port_for_signaling_servers` | **Start of the port range** used by game servers for signaling (WebRTC communication setup) (game server port).                                                                        |
| `game_servers_max_port_for_signaling_servers` | **End of the port range** used by game servers for signaling (game server port).                                                                                                       |
| `game_servers_min_port_for_tcp_listener`      | **Start of the port range** used by game servers for TCP listener (actual data exchange) (game server port).                                                                           |
| `game_servers_max_port_for_tcp_listener`      | **End of the port range** used by game servers for TCP listener (game server port).                                                                                                    |
| `game_servers_ice_config`                     | Configuration for WebRTC ICE servers. You can specify your own **STUN** and/or **TURN** servers here (e.g., via [coturn](https://github.com/coturn/coturn)).        |
| `max_game_sessions`                          | The maximum number of **concurrent game sessions** (i.e., game_server process) that the matchmaking server can handle.                                                                          |
| `max_players_per_game_session`               | The maximum number of **players per game session** (i.e., per game_server process).                                                                                |

---

### Using a Proxy Server (e.g., NGINX)

If you **do not want to use a proxy server**, such as NGINX, which sits between the players and the game servers, then set the field `clients_connecting_via_proxy_server` to `false`.

If you **do want to use a proxy**, set `clients_connecting_via_proxy_server` to `true` and make sure to fill in the `proxy_server_ip` and `proxy_server_port` fields accordingly.

Below is an example NGINX configuration that acts as a WebSocket proxy between players and game servers. This example uses Lua to restrict access only to a specific port range.

The allowed port range in the Lua block **must match** the ranges defined in your `matchmaking-server-config.json` file:

```json
"game_servers_min_port_for_signaling_servers": 45125,
"game_servers_max_port_for_signaling_servers": 46125,
"game_servers_min_port_for_tcp_listener": 45125,
"game_servers_max_port_for_tcp_listener": 46125
```

#### Example NGINX Config (with Lua port filtering)

```nginx
# path: /etc/nginx/sites-enabled/your-config.conf

server {
    listen 45122;

    location ~ ^/ws/(\d+)$ {
        set $target_port $1;

        access_by_lua_block {
            local port = tonumber(ngx.var.target_port)
            if not port or port < 45125 or port > 46125 then
                ngx.status = 403
                ngx.say("Port out of allowed range")
                return ngx.exit(ngx.HTTP_FORBIDDEN)
            end
        }

        rewrite ^/ws/\d+$ / break;

        proxy_pass http://127.0.0.1:$target_port;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_read_timeout 3600;
        proxy_set_header X-Real-IP $remote_addr;
    }
}
```

In this example, only ports `45125` to `46125` are allowed.  
Make sure to update this range to match your actual configured ranges in `matchmaking-server-config.json`.

In order for the nginx config from this example to work, you need to install the nginx extras package.
```bash
apt install nginx-extras
```

