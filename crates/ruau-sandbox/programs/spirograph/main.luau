--!strict
-- A spirograph: a wheel rolls inside a fixed ring, and a pen on the
-- wheel draws a curve. When the curve closes, the next design starts.

-- A design is the radius of the ring, the radius of the wheel, the
-- distance of the pen from the center of the wheel, and a hue.
type Design = { ring: number, wheel: number, pen: number, hue: number }

local DESIGNS: { Design } = {
    { ring = 150, wheel = 54, pen = 40, hue = 200 },
    { ring = 150, wheel = 90, pen = 75, hue = 320 },
    { ring = 150, wheel = 105, pen = 62, hue = 40 },
    { ring = 150, wheel = 36, pen = 30, hue = 150 },
}
local CX, CY = canvas.width / 2, canvas.height / 2
local SPEED = 6 -- radians of the wheel's orbit per second

local function gcd(a: number, b: number): number
    return if b == 0 then a else gcd(b, a % b)
end

-- The center of the wheel after it has orbited `t` radians, and the
-- pen. The wheel turns backward as it rolls along the ring.
local function place(d: Design, t: number)
    local orbit = d.ring - d.wheel
    local spin = orbit / d.wheel * t
    local wx, wy = CX + orbit * math.cos(t), CY + orbit * math.sin(t)
    local px = wx + d.pen * math.cos(spin)
    return wx, wy, px, wy - d.pen * math.sin(spin)
end

local design, t, pause = 1, 0, 0
local curve: { number } = {} -- x1, y1, x2, y2, ...

canvas.animate(function(time: number, delta: number)
    local d = DESIGNS[design]
    -- The pen returns to its start after `wheel / gcd` orbits.
    local closed = 2 * math.pi * d.wheel / gcd(d.ring, d.wheel)
    if #curve == 0 then
        local _, _, px, py = place(d, 0)
        curve = { px, py }
    end
    -- Eight short steps for each frame keep the curve smooth.
    for _ = 1, 8 do
        if t < closed then
            t = math.min(t + SPEED * delta / 8, closed)
            local _, _, px, py = place(d, t)
            table.insert(curve, px)
            table.insert(curve, py)
        end
    end

    canvas.clear("#0b0d13")
    canvas.ring(CX, CY, d.ring, "#2a3142", 2)
    -- A wide faint stroke under a thin bright one makes the curve glow.
    canvas.polyline(curve, canvas.hsl(d.hue, 0.8, 0.6, 0.18), 6)
    canvas.polyline(curve, canvas.hsl(d.hue, 0.8, 0.72), 1.6)
    -- The wheel, the arm that holds the pen, and the pen.
    local wx, wy, px, py = place(d, t)
    canvas.ring(wx, wy, d.wheel, "#8a93a566", 1.5)
    canvas.line(wx, wy, px, py, "#8a93a5", 1)
    canvas.circle(px, py, 3.5, "#f2c466")

    -- A closed curve stays for two seconds, then the next one starts.
    if t >= closed then
        pause += delta
    end
    if pause > 2 then
        design = design % #DESIGNS + 1
        t, pause, curve = 0, 0, {}
    end
end)
print(`{#DESIGNS} designs, one every 5 to 12 seconds`)
