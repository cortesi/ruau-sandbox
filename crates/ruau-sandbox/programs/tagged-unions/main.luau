--!strict
-- A tagged union: each record has a `kind` field with its own string
-- literal type. A test of `kind` narrows the union to one record.

type Circle = { kind: "circle", radius: number }
type Rect = { kind: "rect", width: number, height: number }
type Triangle = { kind: "triangle", base: number, height: number }
type Shape = Circle | Rect | Triangle

local function area(shape: Shape): number
    if shape.kind == "circle" then
        -- Here `shape` is a `Circle`, so `shape.radius` checks.
        return math.pi * shape.radius ^ 2
    elseif shape.kind == "rect" then
        -- Here it is a `Rect`. `shape.radius` would be an error.
        return shape.width * shape.height
    else
        -- Only `Triangle` is left.
        return shape.base * shape.height / 2
    end
end

local shapes: { Shape } = {
    { kind = "circle", radius = 1.5 },
    { kind = "rect", width = 4, height = 2.5 },
    { kind = "triangle", base = 3, height = 4 },
}

local total = 0
for _, shape in shapes do
    local value = area(shape)
    total += value
    print(string.format("%-8s %6.2f", shape.kind, value))
end
print(string.format("%-8s %6.2f", "total", total))
return total
