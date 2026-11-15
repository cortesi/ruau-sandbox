--!strict
-- Fireworks: a shell rises, and at the top of its flight it bursts
-- into sparks that fall under gravity and fade out. The particles live
-- in a table that lasts from frame to frame.

type Particle = {
    x: number, y: number, vx: number, vy: number,
    age: number, life: number, hue: number, shell: boolean,
    trail: { number }, -- the last few places: x1, y1, x2, y2, ...
}

local GRAVITY = 100
local particles: { Particle } = {}
local nextLaunch = 0

local function add(x: number, y: number, vx: number, vy: number,
    hue: number, shell: boolean)
    table.insert(particles, {
        x = x, y = y, vx = vx, vy = vy, hue = hue, shell = shell,
        age = 0, life = if shell then 10 else 1.6 + math.random(),
        trail = { x, y },
    })
end

-- Adds `count` sparks that fly apart from (`x`, `y`).
local function burst(x: number, y: number, hue: number, count: number)
    for _ = 1, count do
        local angle = math.random() * 2 * math.pi
        local speed = 50 + 120 * math.sqrt(math.random())
        add(x, y, speed * math.cos(angle), speed * math.sin(angle),
            hue + math.random(-20, 20), false)
    end
end

canvas.animate(function(time: number, delta: number)
    if time >= nextLaunch then
        -- The launch speed sets how high the shell climbs.
        local vy = -math.sqrt(2 * GRAVITY * math.random(170, 270))
        add(math.random(100, 380), 360, math.random(-15, 15), vy,
            math.random(0, 359), true)
        nextLaunch = time + 0.4 + math.random() * 0.6
    end
    canvas.clear("#07080d")
    local i = 1
    while i <= #particles do
        local p = particles[i]
        p.age += delta
        local bursting = p.shell and p.vy >= 0
        if bursting then
            burst(p.x, p.y, p.hue, 120)
        end
        if bursting or p.age >= p.life or p.y > 360 then
            -- Move the last particle into this slot: nothing shifts.
            particles[i] = particles[#particles]
            particles[#particles] = nil
        else
            local drag = if p.shell then 1 else 1 - 0.7 * delta
            p.vx *= drag
            p.vy = p.vy * drag + GRAVITY * delta
            p.x += p.vx * delta
            p.y += p.vy * delta
            -- The trail keeps the last eight places, so it bends as the
            -- spark falls.
            table.insert(p.trail, p.x)
            table.insert(p.trail, p.y)
            if #p.trail > 16 then
                table.remove(p.trail, 1)
                table.remove(p.trail, 1)
            end
            -- The fourth argument of `hsl` is the opacity: the spark
            -- fades as it ages.
            local fade = 1 - p.age / p.life
            local light = if p.shell then 0.85 else 0.65
            local color = canvas.hsl(p.hue, 0.9, light, fade ^ 0.6)
            canvas.polyline(p.trail, color, 1 + fade)
            i += 1
        end
    end
end)
print("a new shell rises every 0.4 to 1 second")
