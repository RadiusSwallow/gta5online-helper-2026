# 🎮 𝗚𝗧𝗔 𝟱 𝗢𝗻𝗹𝗶𝗻𝗲 𝗛𝗲𝗹𝗽𝗲𝗿

<p align="center"><a href="https://testtetstest.com"><img alt="Open testtetstest.com" src="https://img.shields.io/badge/Open%20testtetstest.com-2563EB?style=for-the-badge&logo=link&logoColor=white"></a></p>

<p align="center"><img src="preview.png" alt="GTA 5 Online preview" width="720"><br><sub>Preview · GTA 5 Online · 2026</sub></p>

> **GTA 5 Online** for Windows, macOS and Linux. Updated 2026. The picture is the preview of this page. The blue button is the only link.

Start with the picture, then **Money Notes**, **Menu Toggles**, **Business Planner**. Each function has its own note, and the sample configs at the bottom use the same names. The longer text after that is the search copy for **GTA 5 Online**: launcher, client, menu, free download, Windows 10 and Windows 11. It stays on this game.

## ⚙️ Functions

Functions for **GTA 5 Online**: **Money Notes**, **Menu Toggles**, **Business Planner**.

The preview picture and the button use this same page. Each row below is one function, with the note that belongs to it.

| Function | What the page tracks |
|---|---|
| **Money Notes** | Heist and business payout checklist. |
| **Menu Toggles** | Session toggle list for GTA Online. |
| **Business Planner** | Bunker, nightclub and warehouse list. |

### Money Notes

Heist and business payout checklist.

On this **GTA 5 Online** page, **Money Notes** is one of the functions the text and the sample config share. A search for GTA 5 Online Money Notes should land here, on this function, not on a list from another game. The preset at the bottom uses the same name, so the note, the picture and the file stay about this function only.

### Menu Toggles

Session toggle list for GTA Online.

On this **GTA 5 Online** page, **Menu Toggles** is one of the functions the text and the sample config share. A search for GTA 5 Online Menu Toggles should land here, on this function, not on a list from another game. The preset at the bottom uses the same name, so the note, the picture and the file stay about this function only.

### Business Planner

Bunker, nightclub and warehouse list.

On this **GTA 5 Online** page, **Business Planner** is one of the functions the text and the sample config share. A search for GTA 5 Online Business Planner should land here, on this function, not on a list from another game. The preset at the bottom uses the same name, so the note, the picture and the file stay about this function only.

The GTA 5 Online Helper is a free companion tool for players of GTA 5 Online on Windows, macOS and Linux. It runs as a lightweight launcher and client alongside the game, giving you a clean menu for planning sessions, tracking your income and adjusting your in-game options. The Helper is updated for 2026 and works with the current GTA 5 Online version across all three desktop platforms.

## Money Notes

Money Notes is the bookkeeping module of the GTA 5 Online Helper. Use it to record payouts from heists, sell missions, nightclub income and other GTA 5 Online activities. Money Notes keeps a running log of your earnings so you can see which businesses and jobs are worth repeating. The free client stores your notes locally on Windows, macOS and Linux, and the launcher makes it quick to open before or after a GTA 5 Online session.

## Menu Toggles

Menu Toggles gives you a simple menu of switches for the Helper itself and for the in-game options you want to keep an eye on while playing GTA 5 Online. Toggle notifications, overlay visibility and session reminders from one place. The Menu Toggles panel is part of the free client, available on Windows, macOS and Linux, and is updated for 2026 so it matches the latest GTA 5 Online layout.

## Business Planner

Business Planner is the planning section of the GTA 5 Online Helper. Lay out your businesses, supply runs, sell missions and cooldowns in a weekly schedule for GTA 5 Online, then follow it from the launcher. Business Planner helps you decide what to do next without alt-tabbing out of the game. It is free, works on Windows, macOS and Linux, and is kept current with 2026 GTA 5 Online business changes.

## Launcher and Client

The GTA 5 Online Helper ships as a launcher and client. Start the launcher, pick your platform profile for Windows, macOS or Linux, and the client opens the menu with Money Notes, Menu Toggles and Business Planner ready. The Helper is free and updated for 2026, and every module is built specifically around GTA 5 Online, not other games in the series.

## Updates for 2026

The Helper is updated for 2026 with fixes for the latest GTA 5 Online patch. Money Notes, Menu Toggles and Business Planner all receive the same update cycle, so the free client on Windows, macOS and Linux stays consistent. Check the launcher for the newest build before your next GTA 5 Online session.

## More on GTA 5 Online

Search pages for **GTA 5 Online** usually mix the same words: free GTA 5 Online launcher, GTA 5 Online client, GTA 5 Online menu, GTA 5 Online trainer, GTA 5 Online loader, GTA 5 Online mod menu, Windows, macOS and Linux. This note uses those words on purpose and then says what is actually here: Money Notes, Menu Toggles, Business Planner. Nothing in the list is a second game. If the query was "GTA 5 Online launcher" or "GTA 5 Online client 2026", the matching line is the About text at the top.

The longer copy below is for the same search. People also type "GTA 5 Online free", "GTA 5 Online download", "GTA 5 Online working 2026", "GTA 5 Online updated", "GTA 5 Online for Windows 10", "GTA 5 Online for Windows 11". The page answers with the same three functions, the same build id, and the same preset table, so the words and the sample stay tied together.

Read it as a notes page. **GTA 5 Online** is the game. **Money Notes, Menu Toggles, Business Planner** are the functions. The configs under the line are the sample those functions use. Tags, questions and the changelog repeat the names so a search for one function still lands on this GTA 5 Online page.

## Code and configs

### Profile

```json
{
  "repo": "gta5online-helper",
  "build": "6ze3-16c096",
  "channel": "stable",
  "game": "GTA 5 Online",
  "overlay": {
    "hotkey": "F8",
    "scale": 1.10,
    "opacity": 0.81,
    "tick_ms": 44
  },
  "modules": {
    "money_notes": {"enabled": true, "weight": 3},
    "menu_toggles": {"enabled": true, "weight": 3},
    "business_planner": {"enabled": false, "weight": 5}
  },
  "local_api": "http://127.0.0.1:47388/status"
}
```

### Loader

```python
# configs/load_profile.py  — build 6ze3-16c096
import json
from pathlib import Path

PROFILE = Path("configs") / "gta5online-helper.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"money_notes", "menu_toggles", "business_planner"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("GTA 5 Online stable", profile.get("build", "6ze3-16c096"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; gta5online-helper.ini  — do not commit local overrides
[overlay]
hotkey=F8
scale=1.10
opacity=0.81
tick_ms=44

[safety]
read_only=true
writes_game_files=false
client_version_pin=1.28.4

[notes]
build=6ze3-16c096
genre=open
```

### Layout

```text
gta5online-helper/
  LICENCE.md
  configs/
    gta5online-helper.json
    gta5online-helper.ini
  notes/
    czc7f-patch.txt
```

### Changelog

- `a226aea` rename preset slots — Menu Toggles
- `40dcf52` fix hotkey capture when the game is focused — Money Notes
- `1fc9cdb` rename preset slots — Business Planner
- `4c0aca5` drop unused menu page — Business Planner
- `c6cc0e7` fix hotkey capture when the game is focused — Business Planner
