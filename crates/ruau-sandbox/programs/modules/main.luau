--!strict
-- This project has three modules. `require` loads another module of
-- the project, and the checker reads the types that it exports.
local geometry = require("./geometry")
local palette = require("./palette")

-- A parameter can have a type that another module exports. The
-- canvas takes the corners as one flat list: x1, y1, x2, y2, ...
local function draw(polygon: geometry.Polygon, swatch: palette.Swatch)
    local flat = {}
    for _, corner in polygon do
        table.insert(flat, corner.x)
        table.insert(flat, corner.y)
        canvas.circle(corner.x, corner.y, 3, swatch.line)
    end
    canvas.polygon(flat, swatch.fill)
    -- The first corner again closes the outline.
    table.insert(flat, flat[1])
    table.insert(flat, flat[2])
    canvas.polyline(flat, swatch.line, 2)
end

local RADIUS = 50
local circle = math.pi * RADIUS ^ 2
canvas.clear(palette.background)
for sides = 3, 8 do
    local column, row = (sides - 3) % 3, (sides - 3) // 3
    local center: geometry.Point = {
        x = 90 + 150 * column,
        y = 95 + 170 * row,
    }
    -- Hover `polygon` and `swatch`: their types come from the modules
    -- `geometry` and `palette`.
    local polygon = geometry.regular(center, RADIUS, sides)
    local swatch = palette.swatch(sides)
    local percent = geometry.area(polygon) / circle * 100

    -- The ring around each polygon is the circle through its corners.
    canvas.ring(center.x, center.y, RADIUS, palette.circle, 1.5)
    draw(polygon, swatch)
    local x, y = center.x - 36, center.y + RADIUS + 12
    local share = string.format("%.1f%% of circle", percent)
    canvas.text(x, y, `{sides} sides`, swatch.label, 12)
    canvas.text(x, y + 16, share, palette.muted, 11)
    print(`{sides} sides: {share}`)
end
