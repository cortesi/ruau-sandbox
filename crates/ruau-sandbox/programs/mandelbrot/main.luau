--!strict
-- The Mandelbrot set, one row of cells per frame. For each cell the
-- loop repeats z = z * z + c. Outside the set z escapes, and the color
-- shows how fast; cells in the set never escape and stay dark. The
-- frames do not clear the canvas, so the rows build up the picture.

local CELL = 3
local COLS, ROWS = canvas.width // CELL, canvas.height // CELL
local MAX_STEPS = 80
-- The part of the complex plane that the canvas shows.
local LEFT, TOP, STEP = -2.3, -1.2, 2.4 / ROWS

-- A palette of 32 colors that blends these stops, from far from the
-- set to near it.
local STOPS: { { number } } = {
    { 6, 8, 22 }, { 18, 42, 104 }, { 46, 112, 200 },
    { 214, 230, 245 }, { 240, 168, 56 },
}
local PALETTE: { string } = {}
for i = 1, 32 do
    local at = (i - 1) / 31 * (#STOPS - 1)
    local k = math.min(math.floor(at), #STOPS - 2) + 1
    local a, b, f = STOPS[k], STOPS[k + 1], at - (k - 1)
    local function mix(c: number): number
        return math.floor(a[c] + (b[c] - a[c]) * f)
    end
    PALETTE[i] = string.format("#%02x%02x%02x", mix(1), mix(2), mix(3))
end

-- The color of the cell at `c`, or `nil` for a cell in the set.
local function color(cx: number, cy: number): string?
    local x, y = 0, 0
    for step = 1, MAX_STEPS do
        local xx, yy = x * x, y * y
        if xx + yy > 16 then
            -- A smooth count of the steps, without visible bands.
            local smooth = step + 1 - math.log(math.log(xx + yy) / 2, 2)
            local t = math.log(math.max(smooth, 1), MAX_STEPS)
            return PALETTE[math.clamp(math.ceil(t * 32), 1, 32)]
        end
        x, y = xx - yy + cx, 2 * x * y + cy
    end
    return nil
end

local row = 0
canvas.clear("#05060a")
canvas.animate(function(time: number, delta: number)
    if row >= ROWS then
        return
    end
    -- Neighbor cells of one color merge into one rectangle.
    local cy = TOP + (row + 0.5) * STEP
    local start, current: string? = 0, nil
    for col = 0, COLS do
        local cx = LEFT + col * STEP
        local c = if col < COLS then color(cx, cy) else nil
        if c ~= current then
            if current then
                local x, width = start * CELL, (col - start) * CELL
                canvas.rect(x, row * CELL, width, CELL, current)
            end
            start, current = col, c
        end
    end
    row += 1
end)
print(`{COLS} by {ROWS} cells, up to {MAX_STEPS} steps each`)
