#!/bin/sh

# stop script on error
set -e

"$(realpath .venv)/bin/python"  assets/create_colors.py
"$(realpath .venv)/bin/python"  assets/create_items.py
"$(realpath .venv)/bin/python"  assets/create_polar_idx.py
"$(realpath .venv)/bin/python"  assets/create_sound_samples.py
"$(realpath .venv)/bin/python"  assets/create_sprite_coords.py
"$(realpath .venv)/bin/python"  assets/create_wallpaper_editor.py
"$(realpath .venv)/bin/python"  assets/create_wallpaper_horizon.py
"$(realpath .venv)/bin/python"  assets/create_wallpaper_vario.py
"$(realpath .venv)/bin/python"  assets/convert_pictures.py
