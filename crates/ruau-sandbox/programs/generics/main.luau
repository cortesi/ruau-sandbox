--!strict
-- Generic functions take type parameters in angle brackets. A call
-- fills them in from its arguments, so each result has a precise type.

local function map<T, U>(list: { T }, f: (T) -> U): { U }
    local out = {}
    for index, value in list do
        out[index] = f(value)
    end
    return out
end

local function filter<T>(list: { T }, keep: (T) -> boolean): { T }
    local out = {}
    for _, value in list do
        if keep(value) then table.insert(out, value) end
    end
    return out
end

-- A generic type alias: a pair of two values of any types.
type Pair<A, B> = { first: A, second: B }

local function zip<A, B>(left: { A }, right: { B }): { Pair<A, B> }
    local out = {}
    for i = 1, math.min(#left, #right) do
        table.insert(out, { first = left[i], second = right[i] })
    end
    return out
end

local numbers = { 1, 2, 3, 4, 5, 6, 7, 8 }
-- Hover `evens`: `{number}`. The callback gets `n: number` from `T`.
local evens = filter(numbers, function(n)
    return n % 2 == 0
end)
-- Hover `names`: `{string}`, since the callback returns a string.
local names = map(evens, function(n)
    return `item {n}`
end)
-- Hover `rows`: `{Pair<string, number>}`.
local rows = zip(names, evens)
for _, row in rows do
    print(`{row.first} squared is {row.second * row.second}`)
end
return #rows
