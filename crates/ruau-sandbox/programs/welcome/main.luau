--!strict
-- Welcome to the Ruau sandbox. Ruau is a pure Rust implementation of
-- Luau: a strict type checker, a bytecode compiler, and a metered VM.
--
-- Edit this script, then press Run. Hover a name to see the type that
-- the checker inferred for it.

type Seed = { x: number, y: number, hue: number }

local GOLDEN_ANGLE = math.pi * (3 - math.sqrt(5))

-- Places `count` seeds on a sunflower spiral around (`cx`, `cy`).
local function sunflower(
    count: number,
    cx: number,
    cy: number,
    spread: number
): { Seed }
    local seeds: { Seed } = {}
    for i = 1, count do
        local radius = spread * math.sqrt(i)
        local angle = i * GOLDEN_ANGLE
        table.insert(seeds, {
            x = cx + radius * math.cos(angle),
            y = cy + radius * math.sin(angle),
            hue = (i * 0.6) % 360,
        })
    end
    return seeds
end

-- `canvas` is a host module: Rust functions with a typed Luau
-- declaration. The checker refuses a call that does not fit the
-- declaration.
canvas.clear("#0c0e14")
local seeds = sunflower(700, canvas.width / 2, canvas.height / 2, 6.2)
for index, seed in seeds do
    local size = 1.5 + 3 * index / #seeds
    canvas.circle(seed.x, seed.y, size, canvas.hsl(seed.hue, 0.8, 0.6))
end

print(`drew {#seeds} seeds`)
return #seeds
