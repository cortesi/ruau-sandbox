--!strict
-- A module returns a table. Its exported types are visible to each
-- module that requires it, as `geometry.Point` and `geometry.Polygon`.

export type Point = { x: number, y: number }
export type Polygon = { Point }

local geometry = {}

-- The corners of a regular polygon with `sides` corners on a circle.
function geometry.regular(
    center: Point,
    radius: number,
    sides: number
): Polygon
    local corners = {}
    for i = 0, sides - 1 do
        -- The first corner is at the top. The y axis points down.
        local angle = -math.pi / 2 + 2 * math.pi * i / sides
        table.insert(corners, {
            x = center.x + radius * math.cos(angle),
            y = center.y + radius * math.sin(angle),
        })
    end
    return corners
end

-- The area of a simple polygon, by the shoelace formula.
function geometry.area(polygon: Polygon): number
    local sum = 0
    for i, a in polygon do
        local b = polygon[i % #polygon + 1]
        sum += a.x * b.y - b.x * a.y
    end
    return math.abs(sum) / 2
end

return geometry
