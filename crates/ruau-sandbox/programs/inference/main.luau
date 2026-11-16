--!strict
-- The checker infers a type wherever the code has no annotation. Hover
-- a name to see the type that it inferred.

-- Hover `area`: the parameters are annotated, and the checker infers
-- the result, `(number, number) -> number`.
local function area(width: number, depth: number)
    return width * depth
end

-- Hover `convert`: it has no annotations, so it is generic,
-- `<a, b>(a, b) -> mul<a, b>`, where `mul<a, b>` is the type of
-- `a * b`. Each call fills in `a` and `b`.
local function convert(value, factor)
    return value * factor
end

-- A table literal gets a record type with one field for each key.
local rooms = {
    { name = "kitchen", width = 4, depth = 3.5 },
    { name = "hall", width = 2, depth = 6 },
    { name = "study", width = 3, depth = 3 },
}

-- Hover `a` or `b`: a function literal takes its parameter types from
-- the call. `table.sort` expects a function of two elements of `rooms`.
table.sort(rooms, function(a, b)
    return area(a.width, a.depth) > area(b.width, b.depth)
end)

-- Hover `largest`: `{ depth: number, name: string, width: number }`.
local largest = rooms[1]

-- Hover `counter`: a function that returns a closure, so its type is
-- `() -> () -> number`.
local function counter()
    local count = 0
    return function()
        count += 1
        return count
    end
end
local nextId = counter()

for _, room in rooms do
    local meters = area(room.width, room.depth)
    -- Hover `feet`: a call with two numbers gives `number`.
    local feet = convert(meters, 10.764)
    local label = `#{nextId()} {room.name}`
    print(`{label}: {meters} m2, {math.round(feet)} ft2`)
end
return largest.name
