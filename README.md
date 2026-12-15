# GTA VI Spotify Radio Linux
### This mod also works for Windows 11!

## Description
- This mod allows your Spotify Audio to be routed to the in game radio with full functionality.
- Can skip songs using X and B on  your Xbox controller (and the other respective mappings for other controllers or keyboard.
- This project is integrated in [Six-Seven Launcher](https://github.com/TyuTheSavage/Six-Seven-Launcher) where it only needs the dependencies, setup is automatic.

## Compatibility
- Tested with Larp on AMD and NVIDIA, Windows and Linux (v1.3.1).
- Tested with Vodka on AMD and NVIDIA, Windows and Linux (v0.7.3 - v0.7.5).
- Spotify client NATIVE for Windows 11.
- Spotify (Launcher) via pacman for Linux (probably other work, but untested).

## Windows
- Download the archive from releases and extract it where your respective translator stores mods.
- Adjust volume via Spotify app, or normalization. You gotta tune it for your system.

## Linux
- You need a few stuff before this can be made to work.
- I used it on CachyOS and installed dependencies with pacman.
- ```sudo pacman -S --needed playerctl pipewire-pulse python-pillow```
- Copy the archive to the translator mod loader folder.
- Start the Python bridge: ```python3 vi_radio_linux.py```
- Volume might be too loud or quiet, tune.

## Credits
- c4k3ss/GTA-VI-Spotify-Radio
