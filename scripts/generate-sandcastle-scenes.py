#!/usr/bin/env python3
"""Generate tests/e2e/sandcastle-scenes.json from upstream Cesium Sandcastle gallery main.js."""
import json
import math
import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RECIPES_PATH = os.path.join(ROOT, "tests", "sandcastle", "full-recipes.json")
GALLERY_DIR = os.path.join(os.path.dirname(ROOT), "cesium", "packages", "sandcastle", "gallery")
OUT_PATH = os.path.join(ROOT, "tests", "e2e", "sandcastle-scenes.json")


def ecef_to_degrees(x, y, z):
    a = 6378137.0
    f = 1.0 / 298.257223563
    b = a * (1.0 - f)
    e2 = 1.0 - (b * b) / (a * a)
    ep2 = (a * a - b * b) / (b * b)
    p = math.hypot(x, y)
    if p < 1e-6:
        lat = math.copysign(math.pi / 2.0, z)
        return [0.0, math.degrees(lat), abs(z) - b]
    theta = math.atan2(z * a, p * b)
    st, ct = math.sin(theta), math.cos(theta)
    lat = math.atan2(z + ep2 * b * st * st * st, p - e2 * a * ct * ct * ct)
    lon = math.atan2(y, x)
    sl = math.sin(lat)
    n = a / math.sqrt(1.0 - e2 * sl * sl)
    h = p / math.cos(lat) - n
    return [math.degrees(lon), math.degrees(lat), h]


def degrees_to_ecef(lon_deg, lat_deg, h=0.0):
    a = 6378137.0
    f = 1.0 / 298.257223563
    e2 = 2.0 * f - f * f
    lon, lat = math.radians(lon_deg), math.radians(lat_deg)
    sl, cl = math.sin(lat), math.cos(lat)
    n = a / math.sqrt(1.0 - e2 * sl * sl)
    return [
        (n + h) * cl * math.cos(lon),
        (n + h) * cl * math.sin(lon),
        (n * (1.0 - e2) + h) * sl,
    ]


def dir_to_hp(pos_ecef, dir_ecef):
    lon_deg, lat_deg, _ = ecef_to_degrees(*pos_ecef)
    lon, lat = math.radians(lon_deg), math.radians(lat_deg)
    sl, cl, so, co = math.sin(lat), math.cos(lat), math.sin(lon), math.cos(lon)
    east = (-so, co, 0.0)
    north = (-sl * co, -sl * so, cl)
    up = (cl * co, cl * so, sl)
    dx, dy, dz = dir_ecef
    nrm = math.sqrt(dx * dx + dy * dy + dz * dz) or 1.0
    dx, dy, dz = dx / nrm, dy / nrm, dz / nrm
    e_c = dx * east[0] + dy * east[1] + dz * east[2]
    n_c = dx * north[0] + dy * north[1] + dz * north[2]
    u_c = dx * up[0] + dy * up[1] + dz * up[2]
    heading = math.atan2(e_c, n_c)
    pitch = math.asin(max(-1.0, min(1.0, u_c)))
    return heading, pitch


def eval_num(expr, num_vars=None):
    expr = expr.strip().rstrip(",").strip()
    if num_vars:
        for k, v in num_vars.items():
            expr = re.sub(rf"\b{re.escape(k)}\b", str(v), expr)
    m = re.match(r"Cesium\.Math\.toRadians\(\s*([+-]?[0-9.]+)\s*\)", expr)
    if m:
        return float(m.group(1)) * 3.141592653589793 / 180.0
    expr = expr.replace("Cesium.Math.PI_OVER_TWO", "1.5707963267948966")
    expr = expr.replace("Cesium.Math.PI_OVER_FOUR", "0.7853981633974483")
    expr = expr.replace("Cesium.Math.PI", "3.141592653589793")
    expr = expr.replace("Math.PI", "3.141592653589793")
    if re.match(r"^[+-]?[0-9.*/+\s()-]+$", expr):
        try:
            return float(eval(expr, {"__builtins__": {}}, {}))
        except Exception:
            return None
    return None


def extract_camera(src):
    num_vars = {}
    for nm in re.finditer(r"(?:const|let|var)\s+(\w+)\s*=\s*([+-]?[0-9]+(?:\.[0-9]+)?)\s*;", src):
        num_vars[nm.group(1)] = float(nm.group(2))

    # First collect any named Cartesian3.fromDegrees(...) or new Cartesian3(...) variables
    pos_vars = {}
    ecef_vars = {}
    for vm in re.finditer(
        r"(?:const|let|var)\s+(\w+)\s*=\s*(?:new\s+)?Cesium\.Cartesian3\.fromDegrees\(\s*([^,]+),\s*([^,]+)(?:,\s*([^,)]+))?\s*,?\s*\)",
        src,
    ):
        lon = eval_num(vm.group(2), num_vars)
        lat = eval_num(vm.group(3), num_vars)
        h = eval_num(vm.group(4), num_vars) if vm.group(4) else 1000.0
        if lon is not None and lat is not None and h is not None:
            pos_vars[vm.group(1)] = [lon, lat, h]
            ecef_vars[vm.group(1)] = degrees_to_ecef(lon, lat, h)
    for vm in re.finditer(
        r"(?:const|let|var)\s+(\w+)\s*=\s*new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)",
        src,
    ):
        x, y, z = eval_num(vm.group(2), num_vars), eval_num(vm.group(3), num_vars), eval_num(vm.group(4), num_vars)
        if x is not None and y is not None and z is not None:
            ecef_vars[vm.group(1)] = [x, y, z]
            if math.hypot(x, y, z) > 100000.0:
                pos_vars[vm.group(1)] = ecef_to_degrees(x, y, z)

    # If Sandcastle.addToolbarMenu is used, restrict camera search to top-level + first Sandcastle.declare block
    cam_src = src
    if "Sandcastle.addToolbarMenu" in src:
        decls = list(re.finditer(r"Sandcastle\.declare\(", src))
        if len(decls) >= 2:
            cam_src = src[: decls[1].start()]

    # Match inline setView/flyTo({ destination: Cartesian3.fromDegrees(...) })
    m = re.search(
        r"(?:setView|flyTo)\(\s*\{[\s\S]*?destination\s*:\s*(?:new\s+)?Cesium\.Cartesian3\.fromDegrees\(\s*([^,]+),\s*([^,]+)(?:,\s*([^)]+))?\)",
        cam_src,
    )
    dest = None
    search_start = 0
    if m:
        lon = eval_num(m.group(1))
        lat = eval_num(m.group(2))
        h = eval_num(m.group(3)) if m.group(3) else 1000.0
        if lon is not None and lat is not None and h is not None:
            dest = [lon, lat, h]
            search_start = m.start()
    else:
        # Match inline setView/flyTo({ destination: new Cesium.Cartesian3(x, y, z) })
        cm = re.search(
            r"(?:setView|flyTo)\(\s*\{[\s\S]*?destination\s*:\s*new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)",
            cam_src,
        )
        if cm:
            x, y, z = eval_num(cm.group(1), num_vars), eval_num(cm.group(2), num_vars), eval_num(cm.group(3), num_vars)
            if x is not None and y is not None and z is not None and math.hypot(x, y, z) > 100000.0:
                dest = ecef_to_degrees(x, y, z)
                search_start = cm.start()
        if dest is None:
            # Match setView/flyTo({ destination: varName })
            vm = re.search(r"(?:setView|flyTo)\(\s*\{[\s\S]*?destination\s*:\s*(\w+)", cam_src)
            if vm and vm.group(1) in pos_vars:
                dest = pos_vars[vm.group(1)]
                search_start = vm.start()

    if dest is not None:
        fly_pos = cam_src.find("camera.flyHome(")
        if fly_pos != -1 and fly_pos < search_start:
            return "default"
        dest[2] = min(max(dest[2], 15.0), 29000000.0)
        cam = {"setView": {"destinationDegrees": dest, "heading": 0.0, "pitch": -1.5707963, "roll": 0.0}}
        om = re.search(r"orientation\s*:\s*\{([^}]+)\}", cam_src[search_start : search_start + 500])
        hpr_inline = re.search(
            r"orientation\s*:\s*(?:new\s+)?Cesium\.HeadingPitchRoll\(\s*([^,]+),\s*([^,]+),\s*([^)]+)\)",
            cam_src[search_start : search_start + 500],
        )
        if om:
            body = om.group(1)
            for key in ("heading", "pitch", "roll"):
                km = re.search(rf"{key}\s*:\s*([^,\n}}]+)", body)
                if km:
                    val = eval_num(km.group(1))
                    if val is not None:
                        cam["setView"][key] = val
        elif hpr_inline:
            for key, idx in (("heading", 1), ("pitch", 2), ("roll", 3)):
                val = eval_num(hpr_inline.group(idx))
                if val is not None:
                    cam["setView"][key] = val
        else:
            # Check orientation: initialOrientation where initialOrientation = HeadingPitchRoll.fromDegrees(h, p, r)
            ovm = re.search(r"orientation\s*:\s*(\w+)", cam_src[search_start : search_start + 500])
            if ovm:
                hpr_m = re.search(
                    rf"{ovm.group(1)}\s*=\s*(?:new\s+)?Cesium\.HeadingPitchRoll\.fromDegrees\(\s*([^,]+),\s*([^,]+),\s*([^)]+)\)",
                    src,
                )
                if hpr_m:
                    for key, idx in (("heading", 1), ("pitch", 2), ("roll", 3)):
                        val = eval_num(hpr_m.group(idx))
                        if val is not None:
                            cam["setView"][key] = val * 3.141592653589793 / 180.0
        return cam
    # Match camera.position = new Cartesian3(...) + camera.direction = new Cartesian3(...)
    pm = re.search(
        r"camera\.position\s*=\s*new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)",
        cam_src,
    )
    dm = re.search(
        r"camera\.direction\s*=\s*new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)",
        cam_src,
    )
    if pm and dm:
        px, py, pz = eval_num(pm.group(1), num_vars), eval_num(pm.group(2), num_vars), eval_num(pm.group(3), num_vars)
        dx, dy, dz = eval_num(dm.group(1), num_vars), eval_num(dm.group(2), num_vars), eval_num(dm.group(3), num_vars)
        if all(v is not None for v in (px, py, pz, dx, dy, dz)) and math.hypot(px, py, pz) > 100000.0:
            heading, pitch = dir_to_hp((px, py, pz), (dx, dy, dz))
            return {
                "setView": {
                    "destinationDegrees": ecef_to_degrees(px, py, pz),
                    "heading": heading,
                    "pitch": pitch,
                    "roll": 0.0,
                }
            }
    # Match camera.lookAt(targetVar, offsetVar_or_Cartesian3)
    lm = re.search(
        r"camera\.lookAt\(\s*(\w+)\s*,\s*(?:new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)|(\w+))\s*\)",
        cam_src,
    )
    if lm and lm.group(1) in ecef_vars:
        tx, ty, tz = ecef_vars[lm.group(1)]
        off = None
        if lm.group(2) is not None:
            ox, oy, oz = eval_num(lm.group(2), num_vars), eval_num(lm.group(3), num_vars), eval_num(lm.group(4), num_vars)
            if all(v is not None for v in (ox, oy, oz)):
                off = (ox, oy, oz)
        elif lm.group(5) and lm.group(5) in ecef_vars:
            off = tuple(ecef_vars[lm.group(5)])
        if off is not None:
            # lookAt offset in CesiumJS default (FIXED) is in ENU at target
            lon_deg, lat_deg, _ = ecef_to_degrees(tx, ty, tz)
            lon, lat = math.radians(lon_deg), math.radians(lat_deg)
            sl, cl, so, co = math.sin(lat), math.cos(lat), math.sin(lon), math.cos(lon)
            ox, oy, oz = off
            ex = tx + (-so * ox - sl * co * oy + cl * co * oz)
            ey = ty + (co * ox - sl * so * oy + cl * so * oz)
            ez = tz + (cl * oy + sl * oz)
            heading, pitch = dir_to_hp((ex, ey, ez), (tx - ex, ty - ey, tz - ez))
            return {
                "setView": {
                    "destinationDegrees": ecef_to_degrees(ex, ey, ez),
                    "heading": heading,
                    "pitch": pitch,
                    "roll": 0.0,
                }
            }
    zm = re.search(
        r"(?:zoomTo|flyTo)\(\s*[^,]+,\s*(?:\{\s*offset\s*:\s*)?new\s+Cesium\.HeadingPitchRange\(\s*([^,]+),\s*([^,]+),\s*([^)]+)\)",
        cam_src,
    )
    if zm:
        h = eval_num(zm.group(1))
        p = eval_num(zm.group(2))
        r = eval_num(zm.group(3))
        if h is not None and p is not None:
            return {
                "lookOffset": {
                    "heading": h,
                    "pitch": max(-1.5707963, min(0.0, p)),
                    "range": r if (r is not None and r >= 10.0) else 0.0,
                }
            }
    if "camera.flyHome(" in cam_src:
        return "default"
    return None


def extract_position_degrees(src):
    def resolve_arg(tok):
        tok = tok.strip()
        try:
            return float(tok)
        except ValueError:
            vm = re.search(rf"\b(?:const|let|var)\s+{re.escape(tok)}\s*=\s*([+-]?[0-9.]+)", src)
            return float(vm.group(1)) if vm else None

    m = re.search(
        r"Cesium\.Cartesian3\.fromDegrees\(\s*([^,)]+)\s*,\s*([^,)]+)(?:\s*,\s*([^,)]+))?",
        src,
    )
    if m:
        lon = resolve_arg(m.group(1))
        lat = resolve_arg(m.group(2))
        if lon is not None and lat is not None:
            h = resolve_arg(m.group(3)) if m.group(3) else None
            if h is None:
                cm = re.search(r"createModel\([^,]+,\s*([+-]?[0-9.]+)\s*\)", src)
                h = float(cm.group(1)) if cm else 0.0
            return [lon, lat, h]
    return [-123.0744619, 44.0503706, 0.0]


def extract_tileset_style(src: str):
    m = re.search(r"new\s+Cesium\.Cesium3DTileStyle\(\s*\{", src)
    if not m:
        return None
    start = m.end() - 1
    depth = 0
    in_str = None
    esc = False
    end = None
    for i in range(start, len(src)):
        ch = src[i]
        if in_str:
            if esc:
                esc = False
            elif ch == "\\":
                esc = True
            elif ch == in_str:
                in_str = None
            continue
        if ch in ("'", '"'):
            in_str = ch
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                end = i + 1
                break
    if not end:
        return None
    body = src[start:end]
    # Convert simple JS object literal to JSON (preserving double-quoted strings)
    body = re.sub(r"//[^\n]*", "", body)
    def norm_str(mm):
        s = mm.group(0)
        return s if s.startswith('"') else json.dumps(s[1:-1])
    body = re.sub(r'"([^"\\]|\\.)*"|\'([^\'\\]|\\.)*\'', norm_str, body)
    body = re.sub(r'([{\[,]\s*)([A-Za-z_]\w*)\s*:', r'\1"\2":', body)
    body = re.sub(r",\s*([}\]])", r"\1", body)
    try:
        val = json.loads(body)
        if isinstance(val, dict) and ("color" in val or "show" in val):
            return val
    except Exception:
        return None
    return None


def extract_post_process(src):
    pp = {}
    if "postProcessStages.bloom" in src:
        pp["bloom"] = True
        pp["bloomIntensity"] = 1.0
        pp["bloomThreshold"] = 0.72
    if "postProcessStages.ambientOcclusion" in src or "createAmbientOcclusionStage" in src:
        pp["ambientOcclusion"] = True
        if re.search(r"ambientOcclusionOnly\s*:\s*true", src):
            pp["aoOnly"] = True
        im = re.search(r"\bintensity\s*:\s*([0-9.]+)", src)
        if im:
            pp["aoIntensity"] = float(im.group(1))
    if "createDepthOfFieldStage" in src:
        pp["depthOfField"] = True
        fm = re.search(r"\bfocalDistance\s*:\s*([0-9.]+)", src)
        if fm:
            pp["focalDistance"] = float(fm.group(1))
        dm = re.search(r"\bdelta\s*:\s*([0-9.]+)", src)
        if dm:
            pp["dofDelta"] = float(dm.group(1))
    if "fogByDistance" in src:
        pp["fog"] = True
        pp["fogDensity"] = 0.008
        if "Color.BLACK" in src:
            pp["fogColor"] = [0.0, 0.0, 0.0, 1.0]
    if "createBlackAndWhiteStage" in src:
        pp["blackAndWhite"] = True
        gm = re.search(r"\bgradations\s*:\s*([0-9.]+)", src)
        if gm:
            pp["bwGradations"] = float(gm.group(1))
    if "createBrightnessStage" in src:
        bm = re.search(r"\bbrightness\s*:\s*([+-]?[0-9.]+)", src)
        pp["brightness"] = float(bm.group(1)) if bm else 0.5
    return pp or None


def extract_particles(vid, src):
    if "ParticleSystem" not in src:
        return None
    if vid == "particle-system":
        return [{
            "positionDegrees": [-75.15787310614596, 39.97862668312678, 0.0],
            "offset": [-4.0, 0.0, 1.4],
            "emitter": "circle",
            "emitterRadius": 2.0,
            "startColor": [0.125, 0.698, 0.667, 0.7],
            "endColor": [1.0, 1.0, 1.0, 0.0],
            "startScale": 1.0,
            "endScale": 5.0,
            "particleSize": [25.0, 25.0],
            "emissionRate": 5.0,
            "minimumSpeed": 1.0,
            "maximumSpeed": 4.0,
            "minimumParticleLife": 1.2,
            "maximumParticleLife": 1.2,
            "warmupSeconds": 2.5,
        }]
    if vid == "particle-system-fireworks":
        palette = [
            [1.0, 0.3, 0.3, 1.0],
            [0.3, 1.0, 0.4, 1.0],
            [0.3, 0.6, 1.0, 1.0],
            [1.0, 0.9, 0.3, 1.0],
            [1.0, 0.4, 0.9, 1.0],
        ]
        systems = []
        for i in range(5):
            ang = i * 1.2566
            off = [35.0 * (i - 2), 18.0 * ((i % 3) - 1), 100.0 + 15.0 * (i % 2)]
            c = palette[i % len(palette)]
            systems.append({
                "positionDegrees": [-75.59777, 40.03883, 0.0],
                "offset": off,
                "emitter": "sphere",
                "emitterRadius": 0.1,
                "startColor": c,
                "endColor": [c[0], c[1], c[2], 0.0],
                "particleSize": [7.0, 7.0],
                "emissionRate": 0.0,
                "minimumSpeed": 90.0,
                "maximumSpeed": 110.0,
                "minimumParticleLife": 0.6,
                "maximumParticleLife": 1.0,
                "lifetime": 10.0,
                "bursts": [{"time": 0.1, "minimum": 120.0, "maximum": 120.0}],
                "warmupSeconds": 0.5 + 0.05 * i,
            })
        return systems
    if vid == "particle-system-tails":
        return [{
            "positionDegrees": [-75.59777, 40.03883, 800.0],
            "offset": [-8.9501, 34.8528, -30.2354],
            "emitter": "cone",
            "emitterAngle": 0.45,
            "startColor": [1.0, 0.55, 0.2, 0.95],
            "endColor": [1.0, 0.85, 0.4, 0.0],
            "startScale": 1.0,
            "endScale": 3.0,
            "particleSize": [12.0, 12.0],
            "emissionRate": 45.0,
            "minimumSpeed": 10.0,
            "maximumSpeed": 30.0,
            "minimumParticleLife": 0.8,
            "maximumParticleLife": 1.5,
            "warmupSeconds": 1.5,
        }]
    if vid == "particle-system-weather":
        return [{
            "positionCartesian": [277096.634865404, 5647834.481964232, 2985563.7039122293],
            "emitter": "box",
            "emitterDimensions": [400.0, 400.0, 200.0],
            "startColor": [1.0, 1.0, 1.0, 0.9],
            "endColor": [1.0, 1.0, 1.0, 0.0],
            "particleSize": [12.0, 12.0],
            "emissionRate": 80.0,
            "minimumSpeed": 10.0,
            "maximumSpeed": 30.0,
            "minimumParticleLife": 3.0,
            "maximumParticleLife": 5.0,
            "gravity": -30.0,
            "warmupSeconds": 2.5,
        }]
    return None


def main():
    recipes = json.load(open(RECIPES_PATH))
    items = recipes["cases"] if isinstance(recipes, dict) and "cases" in recipes else recipes
    variants = [c["id"] for c in items if isinstance(c, dict) and c.get("format") == "variants"]

    scenes = {}
    counts = {"tileset_ion": 0, "tileset_url": 0, "model": 0, "geojson": 0, "terrain": 0}

    for vid in variants:
        main_js = os.path.join(GALLERY_DIR, vid, "main.js")
        if not os.path.exists(main_js):
            continue
        src = open(main_js).read()
        scene = {}

        if (
            "createWorldTerrainAsync" in src
            or "Terrain.fromWorldTerrain" in src
            or "CesiumTerrainProvider.fromIonAssetId" in src
        ):
            scene["terrain"] = True
            counts["terrain"] += 1

        cam = extract_camera(src)

        pp = extract_post_process(src)
        if pp:
            scene["postProcess"] = pp

        parts = extract_particles(vid, src)
        if parts:
            scene["particles"] = parts

        # 1. 3D Tilesets (Ion or SampleData URL)
        ion_m = re.search(r"Cesium3DTileset\.fromIonAssetId\(\s*(\d+)", src)
        url_m = re.search(r"Cesium3DTileset\.fromUrl\(\s*[\"']([^\"']*SampleData/[^\"']+)[\"']", src)
        sample_tileset_m = re.search(r"[\"'](\.\./\.\./SampleData/Cesium3DTiles/[^\"']+tileset\.json)[\"']", src)

        if "createOsmBuildingsAsync" in src:
            scene["tileset"] = {"ionAssetId": 96188}
            counts["tileset_ion"] += 1
        elif "createGooglePhotorealistic3DTileset" in src:
            scene["tileset"] = {"ionAssetId": 2275207}
            counts["tileset_ion"] += 1
        elif ion_m:
            scene["tileset"] = {"ionAssetId": int(ion_m.group(1))}
            counts["tileset_ion"] += 1
        elif url_m or sample_tileset_m:
            raw = (url_m or sample_tileset_m).group(1)
            rel = raw.replace("../../SampleData/", "/tests/SampleData/")
            scene["tileset"] = {"url": rel}
            counts["tileset_url"] += 1

        if "tileset" in scene:
            style = extract_tileset_style(src)
            if style:
                scene["tileset"]["style"] = style

        # 2. glTF Models (when not primarily a 3D Tileset)
        if "tileset" not in scene:
            model_m = re.search(r"(\.\./\.\./SampleData/models/[^\"'`]+\.(?:glb|gltf))", src)
            if model_m:
                uri = model_m.group(1).replace("../../SampleData/", "/tests/SampleData/")
                pos = extract_position_degrees(src)
                min_px = 128.0
                mm = re.search(r"minimumPixelSize\s*:\s*([0-9.]+)", src)
                if mm:
                    min_px = float(mm.group(1))
                scale = 1.0
                sm = re.search(r"\bscale\s*:\s*([0-9.]+)", src)
                if sm:
                    scale = float(sm.group(1))
                max_scale = None
                mxm = re.search(r"maximumScale\s*:\s*([0-9.]+)", src)
                if mxm:
                    max_scale = float(mxm.group(1))
                shape = {
                    "type": "model",
                    "uri": uri,
                    "scale": scale,
                    "minimumPixelSize": min_px,
                }
                if max_scale is not None:
                    shape["maximumScale"] = max_scale
                model_color = [1.0, 1.0, 1.0, 1.0]
                vm_m = re.search(r"const\s+viewModel\s*=\s*\{(.*?)\};", src, re.S)
                if vm_m:
                    vm_body = vm_m.group(1)
                    cm = re.search(r"\bcolor\s*:\s*['\"]([A-Za-z]+)['\"]", vm_body)
                    am = re.search(r"\balpha\s*:\s*([0-9.]+)", vm_body)
                    cbm = re.search(r"\bcolorBlendMode\s*:\s*['\"]([A-Za-z]+)['\"]", vm_body)
                    cbam = re.search(r"\bcolorBlendAmount\s*:\s*([0-9.]+)", vm_body)
                    named = {
                        "white": [1.0, 1.0, 1.0],
                        "red": [1.0, 0.0, 0.0],
                        "green": [0.0, 0.5019608, 0.0],
                        "blue": [0.0, 0.0, 1.0],
                        "yellow": [1.0, 1.0, 0.0],
                        "gray": [0.5019608, 0.5019608, 0.5019608],
                    }
                    if cm and cm.group(1).lower() in named:
                        rgb = named[cm.group(1).lower()]
                        alpha = float(am.group(1)) if am else 1.0
                        model_color = [rgb[0], rgb[1], rgb[2], alpha]
                    if cbm:
                        shape["colorBlendMode"] = cbm.group(1).lower()
                    if cbam:
                        shape["colorBlendAmount"] = float(cbam.group(1))
                ent = {
                    "id": f"{vid}-model",
                    "name": vid,
                    "positionDegrees": pos,
                    "shape": shape,
                    "color": model_color,
                    "fill": True,
                    "outline": False,
                    "outlineColor": [0.0, 0.0, 0.0, 1.0],
                }
                hm = re.search(r"\bheading\s*=\s*([^;\n]+)", src)
                pm = re.search(r"\bpitch\s*=\s*([^;\n]+)", src)
                rm = re.search(r"\broll\s*=\s*([^;\n]+)", src)
                if hm or pm or rm:
                    h_val = eval_num(hm.group(1)) if hm else 0.0
                    p_val = eval_num(pm.group(1)) if pm else 0.0
                    r_val = eval_num(rm.group(1)) if rm else 0.0
                    if h_val is not None and p_val is not None and r_val is not None:
                        ent["headingPitchRoll"] = [h_val, p_val, r_val]
                scene["entities"] = [ent]
                nb_m = re.search(r"numberOfBalloons\s*=\s*(\d+)", src)
                il_m = re.search(r"initialLon\s*=\s*([+-]?[0-9.]+)", src)
                li_m = re.search(r"lonIncrement\s*=\s*([+-]?[0-9.]+)", src)
                la_m = re.search(r"\blat\s*=\s*([+-]?[0-9.]+)", src)
                ht_m = re.search(r"\bheight\s*=\s*([+-]?[0-9.]+)", src)
                if nb_m and il_m and li_m and la_m and ht_m:
                    n_b = int(nb_m.group(1))
                    lon0, dlon, lat0, h0 = float(il_m.group(1)), float(li_m.group(1)), float(la_m.group(1)), float(ht_m.group(1))
                    scene["entities"] = [
                        {**ent, "id": f"{vid}-model-{i}", "positionDegrees": [lon0 + i * dlon, lat0, h0]}
                        for i in range(n_b)
                    ]
                if not cam:
                    vf_m = re.search(r"viewFrom\s*:\s*new\s+Cesium\.Cartesian3\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)\s*,?\s*\)", src)
                    if vf_m:
                        ox, oy, oz = eval_num(vf_m.group(1)), eval_num(vf_m.group(2)), eval_num(vf_m.group(3))
                        if all(v is not None for v in (ox, oy, oz)):
                            tx, ty, tz = degrees_to_ecef(*pos)
                            lon_r, lat_r = math.radians(pos[0]), math.radians(pos[1])
                            sl, cl, so, co = math.sin(lat_r), math.cos(lat_r), math.sin(lon_r), math.cos(lon_r)
                            ex = tx + (-so * ox - sl * co * oy + cl * co * oz)
                            ey = ty + (co * ox - sl * so * oy + cl * so * oz)
                            ez = tz + (cl * oy + sl * oz)
                            heading, pitch = dir_to_hp((ex, ey, ez), (tx - ex, ty - ey, tz - ez))
                            cam = {
                                "setView": {
                                    "destinationDegrees": ecef_to_degrees(ex, ey, ez),
                                    "heading": heading,
                                    "pitch": pitch,
                                    "roll": 0.0,
                                }
                            }
                counts["model"] += 1

        # 3. GeoJSON (skip TopoJSON)
        geo_m = re.search(r"GeoJsonDataSource\.load\(\s*[\"'](\.\./\.\./SampleData/[^\"']+\.(?:geo)?json)[\"']", src)
        if geo_m and "tileset" not in scene and "entities" not in scene:
            scene["geojson"] = {"url": geo_m.group(1).replace("../../SampleData/", "/tests/SampleData/")}
            counts["geojson"] += 1

        globe_cfg = {}
        clr_m = re.search(r"cartographicLimitRectangle\s*=\s*([A-Za-z_]\w*|Cesium\.Rectangle\.fromDegrees\([^)]+\))", src)
        if clr_m:
            expr = clr_m.group(1)
            if expr.startswith("Cesium.Rectangle.fromDegrees"):
                deg_m = re.search(r"fromDegrees\(\s*([^,]+),\s*([^,]+),\s*([^,]+),\s*([^,)]+)", expr)
            else:
                deg_m = re.search(rf"{re.escape(expr)}\s*=\s*Cesium\.Rectangle\.fromDegrees\(\s*([^,]+),\s*([^,]+),\s*([^,]+),\s*([^,)]+)", src)
            if deg_m:
                vals = [eval_num(deg_m.group(i)) for i in range(1, 5)]
                if all(v is not None for v in vals):
                    globe_cfg["cartographicLimitRect"] = [math.radians(v) for v in vals]
        if re.search(r"backFaceCulling\s*=\s*false", src):
            globe_cfg["backFaceCulling"] = False
        if re.search(r"skyAtmosphere\.show\s*=\s*false", src):
            globe_cfg["skyAtmosphereShow"] = False
        cta_m = re.search(r"baseLayer\.colorToAlpha\s*=\s*new\s+Cesium\.Color\(\s*([^,]+),\s*([^,]+),\s*([^,)]+)", src)
        if cta_m:
            r_v, g_v, b_v = eval_num(cta_m.group(1)), eval_num(cta_m.group(2)), eval_num(cta_m.group(3))
            th_m = re.search(r"baseLayer\.colorToAlphaThreshold\s*=\s*([0-9.]+)", src)
            th_v = float(th_m.group(1)) if th_m else 0.004
            if all(v is not None for v in (r_v, g_v, b_v)):
                globe_cfg["colorToAlpha"] = [r_v, g_v, b_v, th_v]
        ff_m = re.search(r"frontFaceAlphaByDistance\s*=\s*new\s+Cesium\.NearFarScalar\(\s*([^,]+),\s*([^,]+),\s*([^,]+),\s*([^,)]+)", src)
        if ff_m:
            vals = [eval_num(ff_m.group(i)) for i in range(1, 5)]
            if all(v is not None for v in vals):
                globe_cfg["translucencyEnabled"] = True
                globe_cfg["frontFaceAlphaByDistance"] = vals
        elif re.search(r"translucency\.enabled\s*=\s*true", src):
            globe_cfg["translucencyEnabled"] = True
        if globe_cfg.get("translucencyEnabled"):
            al_m = re.search(r"const\s+viewModel\s*=\s*\{[^}]*\balpha\s*:\s*([0-9.]+)", src, re.S)
            if al_m:
                globe_cfg["frontFaceAlpha"] = float(al_m.group(1))
        if globe_cfg:
            scene["globe"] = globe_cfg

        if vid == "voxels-in-3d-tiles":
            scene.pop("tileset", None)

        if cam and "tileset" not in scene:
            # For tilesets without explicit camera override, keep Scene's auto-orbit on root bounds unless setView was given
            scene["camera"] = cam
        elif cam and "tileset" in scene:
            scene["camera"] = cam
        elif (
            "tileset" not in scene
            and "entities" not in scene
            and "geojson" not in scene
        ):
            init_src = src
            if "Sandcastle.addToolbarMenu" in src:
                decls = list(re.finditer(r"Sandcastle\.declare\(", src))
                if len(decls) >= 2:
                    init_src = src[: decls[1].start()]
            if not re.search(r"(zoomTo|flyTo|setView|lookAt|trackedEntity|viewBoundingSphere|flyHome)", init_src):
                scene["camera"] = "default"

        if scene:
            scenes[vid] = scene

    for c in recipes["cases"]:
        cid = c["id"]
        if cid in scenes or c.get("framing") != "zoomToEntities":
            continue
        main_js = os.path.join(GALLERY_DIR, cid, "main.js")
        if not os.path.exists(main_js):
            continue
        src = open(main_js).read()
        if not re.search(r"(zoomTo|flyTo|setView|lookAt|trackedEntity|viewBoundingSphere|flyHome)", src):
            scenes[cid] = {"camera": "default"}

    with open(OUT_PATH, "w") as f:
        json.dump(scenes, f, indent=2)
    print(f"Wrote {len(scenes)} scene overrides to {OUT_PATH}: {counts}")


if __name__ == "__main__":
    main()
