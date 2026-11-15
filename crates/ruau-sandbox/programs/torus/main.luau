--!strict
-- A solid torus that turns in 3D. Each frame turns the corners and the
-- normals of the faces, drops the faces that look away, sorts the rest
-- from far to near, and fills each in a shade set by the light.

type Vec = { x: number, y: number, z: number }
type Face = { corners: { number }, normal: Vec }

local RINGS, SIDES, TUBE = 24, 12, 0.42
local DU, DV = 2 * math.pi / RINGS, 2 * math.pi / SIDES

-- The point at the angle `u` around the torus and `v` around its
-- tube, and the normal of the surface there.
local function surface(u: number, v: number): (Vec, Vec)
    local cu, su = math.cos(u), math.sin(u)
    local cv, sv = math.cos(v), math.sin(v)
    local w = 1 + TUBE * cv
    return { x = w * cu, y = w * su, z = TUBE * sv },
        { x = cv * cu, y = cv * su, z = sv }
end

-- The index of a point. Both angles wrap around.
local function at(ring: number, side: number): number
    return ring % RINGS * SIDES + side % SIDES + 1
end

local points: { Vec } = {}
local faces: { Face } = {}
for ring = 0, RINGS - 1 do
    for side = 0, SIDES - 1 do
        points[at(ring, side)] = (surface(ring * DU, side * DV))
        local _, normal = surface((ring + 0.5) * DU, (side + 0.5) * DV)
        local corners = { at(ring, side), at(ring + 1, side),
            at(ring + 1, side + 1), at(ring, side + 1) }
        table.insert(faces, { corners = corners, normal = normal })
    end
end

-- 32 shades, from a face in shadow to a face in the highlight.
local SHADES: { string } = {}
for i = 1, 32 do
    local v = (i - 1) / 31
    local saturation = 0.65 - 0.4 * v ^ 4
    SHADES[i] = canvas.hsl(220 - 30 * v, saturation, 0.12 + 0.68 * v)
end

-- The direction toward the light, and the direction halfway between
-- the light and the viewer: a face that points there mirrors the
-- light into the eye.
local LIGHT: Vec = { x = -0.45, y = -0.6, z = -0.66 }
local HALF: Vec = { x = -0.24, y = -0.33, z = -0.91 }
local function facing(x: number, y: number, z: number, d: Vec): number
    return math.max(0, x * d.x + y * d.y + z * d.z)
end

local sx: { number }, sy: { number }, sz: { number } = {}, {}, {}
local depth: { number }, shade: { string } = {}, {}
canvas.animate(function(time: number, delta: number)
    local ca, sa = math.cos(time * 0.7), math.sin(time * 0.7)
    local cb, sb = math.cos(time * 0.4), math.sin(time * 0.4)
    -- Turns `p` about the x axis, then about the y axis.
    local function turn(p: Vec): (number, number, number)
        local y, z = p.y * ca - p.z * sa, p.y * sa + p.z * ca
        return p.x * cb + z * sb, y, z * cb - p.x * sb
    end
    for k, p in points do
        local x, y, z = turn(p)
        -- Perspective: a point farther away (larger `z`) is smaller.
        local scale = 310 / (z + 3.4)
        sx[k], sy[k], sz[k] = 240 + x * scale, 180 + y * scale, z
    end
    local visible: { number } = {}
    for f, face in faces do
        local nx, ny, nz = turn(face.normal)
        -- A face whose normal points away from the viewer is hidden.
        if nz < 0.25 then
            local c = face.corners
            depth[f] = sz[c[1]] + sz[c[2]] + sz[c[3]] + sz[c[4]]
            local light = 0.8 * facing(nx, ny, nz, LIGHT)
                + 0.5 * facing(nx, ny, nz, HALF) ^ 20
            shade[f] = SHADES[math.floor(math.min(light, 1) * 31) + 1]
            table.insert(visible, f)
        end
    end
    table.sort(visible, function(a, b)
        return depth[a] > depth[b]
    end)
    canvas.clear("#0a0c12")
    for _, f in visible do
        local k = faces[f].corners
        canvas.polygon({ sx[k[1]], sy[k[1]], sx[k[2]], sy[k[2]],
            sx[k[3]], sy[k[3]], sx[k[4]], sy[k[4]] }, shade[f])
    end
end)
print(`{#faces} faces`)
