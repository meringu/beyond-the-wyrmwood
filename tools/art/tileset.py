"""Make a 16 px Wang tileset with PixelLab and save the full response as art/pixellab/tilesets/<name>.json.

python3 tools/art/tileset.py art/pixellab/tilesets/specs.json [name ...]
Spec: {"name": {request body for /create-tileset}, ...}; skips names already made.
Reuse a terrain from an earlier set with lower_base_tile_id / upper_base_tile_id (its terrain_ids), so the
grass in every set is the same grass.
"""
import json, os, sys, time, urllib.request
from pixellab import API, token, call

def get(path):
    req = urllib.request.Request(API + path, headers={"Authorization": "Bearer " + token()})
    try:
        return json.load(urllib.request.urlopen(req, timeout=60))
    except urllib.error.HTTPError as e:
        if e.code in (404, 423, 425):
            return None
        raise

if __name__ == "__main__":
    spec_path = sys.argv[1]
    folder = os.path.dirname(os.path.abspath(spec_path))
    specs = json.load(open(spec_path))
    for name in sys.argv[2:] or specs:
        out = os.path.join(folder, name + ".json")
        if os.path.exists(out):
            continue
        body = dict({"tile_size": {"width": 16, "height": 16}, "view": "high top-down", "detail": "low detail",
                     "shading": "basic shading", "seed": 5}, **specs[name])
        res = call("/create-tileset", body)
        tid = res.get("tileset_id") or res.get("id")
        for _ in range(100):
            time.sleep(6)
            g = get(f"/tilesets/{tid}")
            if g and g.get("tileset", {}).get("tiles"):
                break
        json.dump(g, open(out, "w"))
        print(name, g.get("metadata", {}).get("terrain_ids"))
