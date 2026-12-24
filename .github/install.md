## Install on Linux (Ubuntu 24.04+, Linux Mint 22+, Debian 13+)

With the be spex APT repository (setup on https://bespex.run/apt/), updates come with `apt`:

```bash
sudo apt install {package}
```

Or install the downloaded package with `sudo apt install ./{package}_*_amd64.deb`, or run the AppImage directly
(`chmod +x {name}_*_amd64.AppImage`); it offers updates itself.
Then start **Tasqlet** from the application menu: it lives in the tray. Bind `tasqlet --toggle` to a key to show and
hide it.
