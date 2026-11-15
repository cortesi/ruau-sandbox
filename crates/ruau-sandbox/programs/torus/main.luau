--!strict
-- A wireframe torus that turns in 3D. Each frame rotates its points,
-- projects them with perspective, and joins each point to its
-- neighbors. Far lines are dim, near lines bright.

type Point = { x: number, y: number, z: number }

local RINGS, SIDES = 24, 10

-- The points of the torus: `RINGS` circles of `SIDES` points each.
-- `edges` lists each line as two point indexes in a row.
local points: { Point } = {}
local edges: { number } = {}
for ring = 0, RINGS - 1 do
    local u = 2 * math.pi * ring / RINGS
    for side = 0, SIDES - 1 do
        local v = 2 * math.pi * side / SIDES
        local r = 1 + 0.42 * math.cos(v)
        table.insert(points, {
            x = r * math.cos(u),
            y = r * math.sin(u),
            z = 0.42 * math.sin(v),
        })
        local here = ring * SIDES + side + 1
        local nextRing = (ring + 1) % RINGS * SIDES + side + 1
        local nextSide = ring * SIDES + (side + 1) % SIDES + 1
        table.insert(edges, here)
        table.insert(edges, nextRing)
        table.insert(edges, here)
        table.insert(edges, nextSide)
    end
end

-- One color for each of 12 depth levels, from far to near.
local shades: { string } = {}
for level = 1, 12 do
    local light = 0.1 + 0.055 * level
    shades[level] = canvas.hsl(185 + 5 * level, 0.7, light)
end

local sx: { number }, sy: { number }, sz: { number } = {}, {}, {}

-- Draws the lines whose middle is on one side of `z = 0`: far lines
-- first, so that near lines cover them.
local function drawLines(far: boolean)
    for i = 1, #edges, 2 do
        local a, b = edges[i], edges[i + 1]
        local depth = sz[a] + sz[b]
        if (depth > 0) == far then
            local level = math.clamp(math.ceil(6.5 - depth * 2), 1, 12)
            canvas.line(sx[a], sy[a], sx[b], sy[b], shades[level],
                0.5 + 0.13 * level)
        end
    end
end

canvas.animate(function(time: number, delta: number)
    -- Rotate about the x axis, then about the y axis.
    local ca, sa = math.cos(time * 0.7), math.sin(time * 0.7)
    local cb, sb = math.cos(time * 0.4), math.sin(time * 0.4)
    for k, p in points do
        local y = p.y * ca - p.z * sa
        local z = p.y * sa + p.z * ca
        local x = p.x * cb + z * sb
        z = z * cb - p.x * sb
        -- Perspective: a point farther away (larger `z`) is smaller.
        local scale = 310 / (z + 3.4)
        sx[k], sy[k], sz[k] = 240 + x * scale, 180 + y * scale, z
    end
    canvas.clear("#0a0c12")
    drawLines(true)
    drawLines(false)
end)
print(`{#points} points, {#edges // 2} lines`)
