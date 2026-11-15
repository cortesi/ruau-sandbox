--!strict
-- A fractal tree: each branch draws itself, then two shorter branches
-- at its tip. The depth of the recursion sets the color and the width.

local DEPTH = 10
local SPREAD = math.rad(26)
local SHRINK = 0.76

local branches = 0

-- Draws a branch from (`x`, `y`) at `angle`, in radians from the
-- vertical, then the branches above it.
local function branch(
    x: number,
    y: number,
    angle: number,
    length: number,
    depth: number
)
    local tipX = x + length * math.sin(angle)
    local tipY = y - length * math.cos(angle)
    -- The trunk is brown. The color turns green toward the leaves.
    local t = depth / DEPTH
    local color = canvas.hsl(30 + 90 * t, 0.45 + 0.2 * t, 0.3 + t / 4)
    local width = math.max(1, (DEPTH - depth) * 0.9)
    canvas.line(x, y, tipX, tipY, color, width)
    branches += 1
    if depth < DEPTH then
        -- An uneven split, to a side that alternates with each depth,
        -- makes the tree look less regular.
        local lean = if depth % 2 == 0 then SPREAD else -SPREAD
        local next = length * SHRINK
        branch(tipX, tipY, angle - lean, next, depth + 1)
        branch(tipX, tipY, angle + lean * 0.7, next * 0.9, depth + 1)
    else
        -- A leaf at each tip, its hue set by its position.
        local hue = 95 + 40 * math.sin(tipX)
        canvas.circle(tipX, tipY, 2, canvas.hsl(hue, 0.6, 0.6))
    end
end

canvas.clear("#0c0e14")
canvas.rect(0, 340, canvas.width, 20, "#1a1f2b")
branch(canvas.width / 2, 340, 0, 74, 0)
canvas.text(12, 12, `fractal tree, depth {DEPTH}`, "gray", 13)
print(`drew {branches} branches`)
return branches
