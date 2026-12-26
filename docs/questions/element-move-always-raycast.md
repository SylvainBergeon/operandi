# Element Move: Always Raycast off, in Wireframe views

The measured rules are built (EMV-01..09, `viewport/tweak_view.rs`). Open:

- **EMV-Q01 (open).** A near and a far element both within reach, or exactly
  lined up: is one grabbed or all, and which? Until it's measured the visible
  one is grabbed, as with the box on; the far side only when nothing visible
  is in reach.
- **EMV-Q02 (open).** Do Auto Center, Edge Center and Polygon Center act like
  Auto, Edge and Polygon? Until then the box changes nothing in them.
- **EMV-Q03 (open).** In Mode Polygon the "every polygon there" rule (EMV-07)
  was measured on far wires. Operandi applies it to near wires too.
- **EMV-Q04 (open).** The Element falloff's own Always Raycast is still only
  stored, and Element Push has none: neither was looked at.
