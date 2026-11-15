--!strict
-- This project has three modules. `require` loads another module of
-- the project, and the checker reads the types that it exports.
local geometry = require("./geometry")
local palette = require("./palette")

-- A parameter can have a type that another module exports.
local function outline(polygon: geometry.Polygon, color: string)
    for i, a in polygon do
        local b = polygon[i % #polygon + 1]
        canvas.line(a.x, a.y, b.x, b.y, color, 2)
        canvas.circle(a.x, a.y, 3, color)
    end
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

    -- The disc behind each polygon is the circle through its corners.
    canvas.circle(center.x, center.y, RADIUS, palette.disc)
    outline(polygon, swatch.fill)
    local x, y = center.x - 36, center.y + RADIUS + 12
    local share = string.format("%.1f%% of circle", percent)
    canvas.text(x, y, `{sides} sides`, swatch.label, 12)
    canvas.text(x, y + 16, share, palette.muted, 11)
    print(`{sides} sides: {share}`)
end
