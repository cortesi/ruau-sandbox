--!strict
-- A spirograph: a wheel rolls inside a fixed ring, and a pen on the
-- wheel draws a curve. When the curve closes, the next design starts.

-- A design is the radius of the ring, the radius of the wheel, and the
-- distance of the pen from the center of the wheel.
type Design = { ring: number, wheel: number, pen: number }

local DESIGNS: { Design } = {
    { ring = 150, wheel = 54, pen = 40 },
    { ring = 150, wheel = 90, pen = 75 },
    { ring = 150, wheel = 105, pen = 62 },
    { ring = 150, wheel = 36, pen = 30 },
}
local CX, CY = canvas.width / 2, canvas.height / 2
local SPEED = 6 -- radians of the wheel's orbit per second

local function gcd(a: number, b: number): number
    return if b == 0 then a else gcd(b, a % b)
end

-- The center of the wheel and the pen when the wheel has orbited
-- `t` radians around the ring.
local function place(
    d: Design,
    t: number
): (number, number, number, number)
    local orbit = d.ring - d.wheel
    -- The wheel turns backward as it rolls along the ring.
    local spin = orbit / d.wheel * t
    local wx, wy = CX + orbit * math.cos(t), CY + orbit * math.sin(t)
    local px = wx + d.pen * math.cos(spin)
    local py = wy - d.pen * math.sin(spin)
    return wx, wy, px, py
end

local design, t, pause = 1, 0, 0
local xs: { number }, ys: { number }, colors: { string } = {}, {}, {}

canvas.animate(function(time: number, delta: number)
    local d = DESIGNS[design]
    -- The pen returns to its start after `wheel / gcd` orbits.
    local closed = 2 * math.pi * d.wheel / gcd(d.ring, d.wheel)
    if t >= closed then
        pause += delta
    end
    -- Three short steps for each frame keep the curve smooth.
    for _ = 1, 3 do
        if #xs > 0 and t >= closed then
            break
        end
        if #xs > 0 then
            t = math.min(t + SPEED * delta / 3, closed)
        end
        local _, _, px, py = place(d, t)
        table.insert(xs, px)
        table.insert(ys, py)
        -- The hue moves from blue to pink along the curve.
        local hue = 190 + 150 * t / closed
        table.insert(colors, canvas.hsl(hue, 0.7, 0.62))
    end

    canvas.clear("#0b0d13")
    canvas.circle(CX, CY, d.ring, "#141925")
    for i = 2, #xs do
        canvas.line(xs[i - 1], ys[i - 1], xs[i], ys[i], colors[i], 2)
    end
    -- The wheel, the arm that holds the pen, and the pen.
    local wx, wy, px, py = place(d, t)
    canvas.circle(wx, wy, d.wheel, "#ffffff0d")
    canvas.line(wx, wy, px, py, "#8a93a5", 1)
    canvas.circle(px, py, 3.5, "#f2c466")

    -- A closed curve stays for two seconds, then the next one starts.
    if pause > 2 then
        design = design % #DESIGNS + 1
        t, pause = 0, 0
        xs, ys, colors = {}, {}, {}
    end
end)
print(`{#DESIGNS} designs, one every 5 to 12 seconds`)
