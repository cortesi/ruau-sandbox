--!strict
-- Welcome to the Ruau sandbox. Ruau is a pure Rust implementation of
-- Luau: a strict type checker, a bytecode compiler, and a metered VM.
--
-- Edit this script, then press play. Hover a name to see the type that
-- the checker inferred for it.

-- A seed of the spiral: its distance from the center, its angle, and
-- its hue.
type Seed = { radius: number, angle: number, hue: number }

local GOLDEN_ANGLE = math.pi * (3 - math.sqrt(5))
local CX = canvas.width / 2
local CY = canvas.height / 2

-- Places `count` seeds on a sunflower spiral, `spread` units apart.
-- Each seed turns by the golden angle from the one before.
local function sunflower(count: number, spread: number): { Seed }
    local seeds: { Seed } = {}
    for i = 1, count do
        table.insert(seeds, {
            radius = spread * math.sqrt(i),
            angle = i * GOLDEN_ANGLE,
            hue = (i * 0.6) % 360,
        })
    end
    return seeds
end

local seeds = sunflower(700, 6.2)

-- Draws the seeds at `time` seconds: the spiral turns slowly, and the
-- hues drift around the color wheel.
local function draw(time: number)
    canvas.clear("#0c0e14")
    for index, seed in seeds do
        local angle = seed.angle + time * 0.12
        local x = CX + seed.radius * math.cos(angle)
        local y = CY + seed.radius * math.sin(angle)
        local color = canvas.hsl(seed.hue + time * 24, 0.8, 0.6)
        canvas.circle(x, y, 1.5 + 3 * index / #seeds, color)
    end
end

-- `canvas` is a host module: Rust functions with a typed Luau
-- declaration. `canvas.animate` asks the host to call a function
-- before each repaint, with the seconds since the animation began.
draw(0)
canvas.animate(function(time: number, delta: number)
    draw(time)
end)

print(`drew {#seeds} seeds`)
return #seeds
