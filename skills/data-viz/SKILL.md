---
name: data-viz
description: >-
  Design dashboards, charts, and tables. Use when data must be read quickly and accurately. Triggers: dashboard, chart, graph, table, data visualization, KPI, analytics, "make this data clear".
---

# Data Viz

## Rule
A chart has one message. If you cannot say the message in one sentence, the
chart is not ready.

## Layout
- **Summary top-left.** The metric users act on most goes where the eye lands first.
- Push detail behind an interaction — do not show every breakdown at once.
- Group by decision, not by data source. A revenue dashboard reads: total
  revenue → drivers (conversion, AOV) → breakdown by channel.
- Remove non-data ink: gridlines that add nothing, borders, 3D, shadows.

## Chart selection
- Compare categories: sorted bar chart.
- Trend over time: line chart.
- Part of whole: use sparingly — a bar is usually more accurate than a pie.
- **Use the same chart type for comparable data** so the reader can compare
  without re-learning the encoding.

## Color
- Highlight the exception, not everything. One accent, grey for context.
- No "Skittles effect" — a different color for every category destroys meaning.
- Colorblind-safe palette; never rely on red/green alone.

## Tables
Right-align numbers, left-align text, one decimal convention, show units.

## Trust layer
State metric definition, data source, refresh cadence, and known gaps. A
dashboard without provenance is a rumor.

## Output
The chart spec: message, chart type, encoding, color role, annotation, and
the one number that matters.

## Failure modes
- Decorative charts with no decision attached.
- Truncated y-axis exaggerating change without a label.
- Too many charts on one screen.
- Numbers in thousands written as raw millions.
