--!strict
-- Each block below holds one mistake. The checker reports all of them
-- before the script runs, so this example does not run. Fix a line to
-- clear its error.

type Point = { x: number, y: number }

local function distance(a: Point, b: Point): number
    return math.sqrt((a.x - b.x) ^ 2 + (a.y - b.y) ^ 2)
end

local origin: Point = { x = 0, y = 0 }

-- An unknown name: `orgin` is a misspelling of `origin`.
print(orgin)

-- A wrong argument type: `distance` takes two points, not a string.
print(distance(origin, "3, 4"))

-- A missing field: a `Point` must have a `y`.
local corner: Point = { x = 10 }

-- A wrong argument count: `distance` takes two arguments.
print(distance(origin))

-- An optional value without a check: `table.find` returns `nil` when
-- the value is absent, so `index` is a `number?`.
local index = table.find({ "x", "y" }, "y")
print(index + 1)

-- A wrong call of a host module: the third argument of `canvas.circle`
-- is the radius, a number.
canvas.circle(240, 180, "red")
