---
name: tool-agnostic
description: >-
  Choose the right design tool and fallback for the job: Claude Code, image models, vector tools, no-code. Use when the user wants to know alternatives or avoid lock-in. Triggers: "what tool", alternative, "can I do this without Figma", workflow, stack.
---

# Tool Agnostic

## The decision table
| Job | First choice | Fallback | Avoid |
|---|---|---|---|
| UI layout | HTML/CSS (agent-written) | Figma via MCP | Blank canvas with no assets |
| Graphic / poster | SVG + real assets | Image gen for texture | Pure HTML flex layout |
| Logo | SVG programmatic | Vector model (Recraft) | One AI raster image |
| Packaging mockup | Image gen, 3-block prompt | 3D render | Vague one-paragraph prompt |
| Illustration | SVG primitives | Image gen for texture | Mixed styles |
| Video | Library footage | Gen for specific shot | Gen for generic B-roll |
| Prototype | Code + browser | Figma prototype | Static screenshot only |

## Rule
The tool is not the skill. The skill is the decision. If the workflow requires
a specific tool, state the fallback. Never make the user learn Figma to get
good design work.

## Output
For every job, state: **tool, fallback, and why.**
