#!/usr/bin/env python3
"""Validate the structural contract of an Excalidraw scene or library."""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path
from typing import Any


def finite(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)


def check_element(element: Any, index: int, ids: set[str], errors: list[str]) -> None:
    if not isinstance(element, dict):
        errors.append(f"element[{index}] must be an object")
        return
    element_id = element.get("id")
    if not isinstance(element_id, str) or not element_id:
        errors.append(f"element[{index}] has no non-empty id")
    elif element_id in ids:
        errors.append(f"duplicate element id: {element_id}")
    else:
        ids.add(element_id)

    kind = element.get("type")
    if not isinstance(kind, str) or not kind:
        errors.append(f"element[{index}] has no type")
    for key in ("x", "y", "width", "height"):
        if not finite(element.get(key)):
            errors.append(f"element[{index}] has non-finite {key}")

    group_ids = element.get("groupIds")
    if group_ids is not None and (
        not isinstance(group_ids, list) or any(not isinstance(group, str) or not group for group in group_ids)
    ):
        errors.append(f"element[{index}] has malformed groupIds")
    custom_data = element.get("customData")
    if custom_data is not None and not isinstance(custom_data, dict):
        errors.append(f"element[{index}] has malformed customData")

    if kind in {"line", "arrow"}:
        points = element.get("points")
        if not isinstance(points, list) or len(points) < 2:
            errors.append(f"element[{index}] line or arrow needs at least two points")
        else:
            for point_index, point in enumerate(points):
                if (
                    not isinstance(point, list)
                    or len(point) != 2
                    or not finite(point[0])
                    or not finite(point[1])
                ):
                    errors.append(f"element[{index}] has malformed points[{point_index}]")
    if kind == "text":
        if not isinstance(element.get("text"), str):
            errors.append(f"element[{index}] text element has no text string")
        if "fontSize" in element and not finite(element["fontSize"]):
            errors.append(f"element[{index}] text has non-finite fontSize")


def validate_scene(data: Any) -> tuple[list[dict], list[str]]:
    errors: list[str] = []
    if not isinstance(data, dict) or data.get("type") != "excalidraw":
        return [], ["root type must be excalidraw"]
    elements = data.get("elements")
    if not isinstance(elements, list):
        return [], ["root elements must be an array"]
    ids: set[str] = set()
    for index, element in enumerate(elements):
        check_element(element, index, ids, errors)
    files = data.get("files", {})
    if not isinstance(files, dict):
        errors.append("root files must be an object")
    elif isinstance(elements, list):
        for index, element in enumerate(elements):
            if isinstance(element, dict) and element.get("type") == "image":
                file_id = element.get("fileId")
                if file_id is not None and file_id not in files:
                    errors.append(f"element[{index}] image references missing fileId {file_id}")
    return [element for element in elements if isinstance(element, dict)], errors


def validate_library(data: Any) -> tuple[int, list[str]]:
    errors: list[str] = []
    items = data.get("libraryItems") if isinstance(data, dict) else None
    if not isinstance(items, list):
        return 0, ["libraryItems must be an array"]
    total = 0
    for item_index, item in enumerate(items):
        if not isinstance(item, dict) or not isinstance(item.get("elements"), list):
            errors.append(f"libraryItems[{item_index}] needs an elements array")
            continue
        ids: set[str] = set()
        for element_index, element in enumerate(item["elements"]):
            check_element(element, element_index, ids, errors)
        total += len(item["elements"])
    return total, errors


def bounds(elements: list[dict]) -> tuple[float, float, float, float] | None:
    active = [element for element in elements if not element.get("isDeleted", False)]
    if not active:
        return None
    left = min(float(element["x"]) for element in active)
    top = min(float(element["y"]) for element in active)
    right = max(float(element["x"]) + float(element["width"]) for element in active)
    bottom = max(float(element["y"]) + float(element["height"]) for element in active)
    return left, top, right, bottom


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("path", type=Path)
    parser.add_argument("--kind", choices=("auto", "scene", "library"), default="auto")
    args = parser.parse_args()
    try:
        raw = args.path.read_bytes()
        data = json.loads(raw)
    except (OSError, json.JSONDecodeError) as error:
        print(f"invalid JSON: {error}", file=sys.stderr)
        return 1

    kind = args.kind
    if kind == "auto":
        kind = "library" if isinstance(data, dict) and "libraryItems" in data else "scene"
    if kind == "library":
        count, errors = validate_library(data)
        summary = f"libraryItems elements={count}"
    else:
        elements, errors = validate_scene(data)
        active = sum(not element.get("isDeleted", False) for element in elements)
        scene_bounds = bounds(elements)
        bounds_text = "none" if scene_bounds is None else ",".join(f"{value:g}" for value in scene_bounds)
        summary = f"elements={len(elements)} active={active} bounds={bounds_text}"

    if errors:
        for error in errors:
            print(f"error: {error}", file=sys.stderr)
        return 1
    digest = hashlib.sha256(raw).hexdigest()[:16]
    print(f"valid: {args.path} {summary} sha256={digest}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
