#!/usr/bin/env python3
"""Rebuild the M01 4 km runtime grid from the two attributed Harz cutouts."""

import argparse
import hashlib
from pathlib import Path
import tempfile

import numpy as np
import rasterio

from export_heightfield import export

ASSETS = Path(__file__).resolve().parents[1] / "assets/m01"
HEADER = len(b"OpenSC heightfield 1\n") + 20
SOURCES = [
    ("m01-terrain-4km.tif", "53f49185bb13fe75b9cc9c951f14fcbe116bce6d0f0494832add2e70673edb06",
     (622700, 5728000, 626700, 5732000), (1680, 1950)),
    ("m01-core-1km.tif", "73b03fcce51ee61b8116b74ee9dff5269737989f5d194203a61bd35f27b86be2",
     (624200, 5729500, 625200, 5730500), (180, 450)),
]


def build(directory):
    with tempfile.TemporaryDirectory() as scratch:
        layers = []
        for name, checksum, bounds, spawn in SOURCES:
            src = directory / name
            if hashlib.sha256(src.read_bytes()).hexdigest() != checksum:
                raise ValueError(f"Unexpected source file: {name}")
            with rasterio.open(src) as raster:
                if raster.crs.to_epsg() != 25832 or tuple(raster.bounds) != bounds:
                    raise ValueError(f"Unexpected coordinate system or bounds: {name}")
            target = Path(scratch) / (name + ".heightfield")
            export(src, target, spacing=4, height_origin=420, spawn=spawn)
            layers.append(target.read_bytes())
    overview, core = layers
    if core != (ASSETS / "first-area.heightfield").read_bytes():
        raise ValueError("Central cutout no longer matches the approved playtest grid")

    # Identical vertices across the playable village and the original save area.
    # Feather the last 48 m inside the high-resolution survey on all four sides.
    surface = np.frombuffer(overview, "<f4", offset=HEADER).reshape(1000, 1000).copy()
    detail = np.frombuffer(core, "<f4", offset=HEADER).reshape(250, 250)
    axis = np.arange(250)
    distance = np.minimum(axis, 249 - axis)
    t = np.minimum.outer(distance, distance).clip(0, 12) / 12
    weight = t * t * (3 - 2 * t)
    overlap = surface[375:625, 375:625]
    overlap[:] = detail * weight + overlap * (1 - weight)
    assert np.array_equal(overlap[12:-12, 12:-12], detail[12:-12, 12:-12])
    return overview[:HEADER] + surface.tobytes()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Directory containing the two source TIFF files")
    args = parser.parse_args()
    output = ASSETS / "still-water.heightfield"
    output.write_bytes(build(args.directory))
    print(output.name, hashlib.sha256(output.read_bytes()).hexdigest())
