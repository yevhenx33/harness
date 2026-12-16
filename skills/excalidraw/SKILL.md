---
name: excalidraw
description: Create, inspect, replicate, validate, embed, and export editable Excalidraw scenes and libraries. Use for .excalidraw or .excalidrawlib files, pixel-sensitive diagram replication, Excalidraw React integration, Mermaid-to-Excalidraw conversion, library-shape reuse, and Excalidraw MCP App workflows.
---

# Excalidraw

Keep the semantic, editable scene as the source of truth. Treat PNG, SVG,
clipboard output, hosted links, and chat widgets as delivery surfaces derived
from that scene.

## Operating contract

1. Map the request to one surface before editing:

   - exact replication: inspect the reference, preserve geometry and layering,
     and use the original library geometry for special shapes;
   - ordinary flowchart: use native elements or Mermaid conversion, then
     inspect every unsupported shape;
   - embedded editor: use the official React component with client-only
     loading, initialData, onChange, onLibraryChange, and excalidrawAPI;
   - interactive chat drawing: use the official Excalidraw MCP App only when
     the user authorizes the connector or local server.

2. Preserve editability. Use grouped elements for composite symbols, stable
   IDs, explicit points for lines and arrows, and customData for domain
   identity. Do not replace a semantic shape with a raster image or a
   renderer-specific special case.

3. Preserve the owning representation:

   - keep .excalidraw JSON canonical for scenes;
   - keep .excalidrawlib canonical for reusable libraries;
   - derive PNG or SVG only at the publishing boundary;
   - pin the renderer/package version when visual parity matters;
   - validate before export and after any automated edit.

4. Use the official Flow Chart Symbols library for document, database, and
   other non-primitive symbols when matching an existing Excalidraw drawing.
   Preserve the library item's groupIds and text element. Do not approximate a
   document symbol with a rectangle plus an unrelated wave.

5. Use customData rather than overloaded labels for machine identity. Keep
   human-readable labels visible, but put stable IDs, source keys, and role
   metadata in customData. Preserve unknown fields when round-tripping.

6. Prefer official JavaScript export utilities when the package is available.
   A Python or Pillow renderer is a fallback preview only; label it as a
   fallback and do not claim pixel parity without comparing output to the
   official renderer.

7. Run the bundled validator on every scene or library before handoff:

   Set `SKILL_DIR` to the directory containing this SKILL.md.

   `"${SKILL_DIR:?}/scripts/validate_scene.py" path/to/file.excalidraw`

   Fail on duplicate IDs, malformed geometry, missing line points, broken
   image-file references, malformed text, or invalid group/custom metadata.
   Report the element count, active count, bounds, and content hash.

## Selection rules

Use native Excalidraw elements when the diagram needs exact hand placement,
library symbols, custom geometry, or pixel-sensitive parity.

Use Mermaid conversion when the diagram is a conventional flowchart and its
supported shapes are sufficient. Inspect the result because unsupported
Mermaid shapes fall back to rectangles and cannot reproduce every library
symbol.

Use an embedded Excalidraw editor when the user needs direct editing,
selection, library installation, or controlled persistence. Keep the editor
client-side; Excalidraw does not support server-side rendering.

Use the official MCP App for conversational, interactive drawing only as an
optional adapter. Keep repository scenes and checkpoints under local control.
Do not install an unofficial MCP server, upload private scenes, or depend on a
remote checkpoint without explicit authorization and a security review.

## Visual and structural checks

Check these before declaring success:

- scene JSON opens as an Excalidraw scene and contains no accidental deleted
  or duplicate active elements;
- composite library items remain grouped and labels remain attached to their
  intended shape;
- arrows have the intended direction, bindings, and draw order;
- dashed or dotted connectors sit at the intended coordinates rather than
  being visually inferred from neighboring layers;
- step markers have centered numerals and do not drift when their circle moves;
- text contrast, font family, and background colors remain intentional;
- the editable file and exported artifact describe the same scene.

For visual parity, render at the same dimensions, compare the reference and
output, then inspect a difference image or overlay. Geometry parity without
font and renderer parity is not pixel parity.

## MCP App conventions

When using the official MCP App, send a cameraUpdate before drawing, keep
camera dimensions near 4:3, draw backgrounds before shapes and labels before
arrows, and use checkpoints for incremental edits. Treat user edits received
from the widget as authoritative for the next edit. Keep MCP App state
separate from the repository's canonical scene until explicitly saved.

## References

Load the source map when choosing an integration surface or explaining a
capability boundary: references/source-map.md.
