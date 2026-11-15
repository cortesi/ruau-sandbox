--!strict
-- A tagged union: each record has a `kind` field with its own string
-- literal type. A test of `kind` narrows the union to one record.

type Circle = { kind: "circle", radius: number }
type Rect = { kind: "rect", width: number, height: number }
type Triangle = { kind: "triangle", base: number, height: number }
type Shape = Circle | Rect | Triangle

local function area(shape: Shape): number
    if shape.kind == "circle" then
        -- Hover `shape` here: it is a `Circle`, so `radius` is a field.
        return math.pi * shape.radius ^ 2
    elseif shape.kind == "rect" then
        -- Here it is a `Rect`. `shape.radius` would be an error.
        return shape.width * shape.height
    else
        -- Only `Triangle` is left.
        return shape.base * shape.height / 2
    end
end

-- Draws `shape` on the line `y = 220`, centered on `x`, 30 units to 1.
local function draw(shape: Shape, x: number, color: string)
    if shape.kind == "circle" then
        local r = shape.radius * 30
        canvas.circle(x, 220 - r, r, color)
    elseif shape.kind == "rect" then
        local w, h = shape.width * 30, shape.height * 30
        canvas.rect(x - w / 2, 220 - h, w, h, color)
    else
        -- The canvas has no triangle, so stack lines that narrow.
        local w, h = shape.base * 30, shape.height * 30
        for up = 0, h, 1.5 do
            local half = w / 2 * (1 - up / h)
            local y = 220 - up
            canvas.line(x - half, y, x + half, y, color, 2)
        end
    end
end

local shapes: { Shape } = {
    { kind = "circle", radius = 1.5 },
    { kind = "rect", width = 4, height = 2.5 },
    { kind = "triangle", base = 3, height = 4 },
}
canvas.clear("#0c0e14")
local total = 0
for index, shape in shapes do
    local value = area(shape)
    total += value
    local label = string.format("%s %.2f", shape.kind, value)
    draw(shape, 120 * index, canvas.hsl(200 + 50 * index, 0.6, 0.65))
    canvas.text(120 * index - 40, 236, label, "#8a93a5", 13)
end
print(string.format("total area %.2f", total))
return total
