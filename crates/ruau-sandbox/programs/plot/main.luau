--!strict
-- Plots three functions with a grid, labeled axes, and a legend.

type Series = { label: string, color: string, f: (number) -> number }

local LEFT, RIGHT, TOP, BOTTOM = 44, 464, 40, 320
local X_MIN, X_MAX, Y_MIN, Y_MAX = -6, 6, -1.25, 1.25
local GRID, AXIS, LABEL = "#1e2430", "#8a93a5", "#5c6475"
local STEPS = 240

-- Maps a point of the plane to canvas units, where y points down.
local function toCanvas(x: number, y: number): (number, number)
    local u = LEFT + (x - X_MIN) / (X_MAX - X_MIN) * (RIGHT - LEFT)
    local v = BOTTOM - (y - Y_MIN) / (Y_MAX - Y_MIN) * (BOTTOM - TOP)
    return u, v
end

canvas.clear("#0c0e14")
for x = X_MIN, X_MAX do
    local u = toCanvas(x, 0)
    canvas.line(u, TOP, u, BOTTOM, if x == 0 then AXIS else GRID, 1)
    canvas.text(u - 4, BOTTOM + 6, tostring(x), LABEL, 10)
end
for y = -1, 1, 0.5 do
    local _, v = toCanvas(0, y)
    canvas.line(LEFT, v, RIGHT, v, if y == 0 then AXIS else GRID, 1)
    canvas.text(LEFT - 28, v - 6, string.format("%4.1f", y), LABEL, 10)
end

local series: { Series } = {
    { label = "sin x", color = "#82aaff", f = math.sin },
    { label = "tanh x", color = "#f7a85b", f = math.tanh },
    { label = "gaussian", color = "#6ddb8b", f = function(x)
        return math.exp(-x ^ 2 / 2)
    end },
}
for index, s in series do
    -- Each curve is a chain of short lines between samples.
    local u0, v0 = toCanvas(X_MIN, s.f(X_MIN))
    for step = 1, STEPS do
        local x = X_MIN + (X_MAX - X_MIN) * step / STEPS
        local u1, v1 = toCanvas(x, s.f(x))
        canvas.line(u0, v0, u1, v1, s.color, 2)
        u0, v0 = u1, v1
    end
    canvas.rect(LEFT + 110 * index - 110, 18, 14, 3, s.color)
    canvas.text(LEFT + 110 * index - 90, 12, s.label, s.color, 12)
end
print(`plotted {#series} functions with {STEPS} segments each`)
