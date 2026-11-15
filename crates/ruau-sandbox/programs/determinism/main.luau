--!strict
-- A run is deterministic: this script prints the same lines each time
-- it runs. The host fixes the clock and the seed of the random number
-- generator, so no output depends on when or where the script runs.

-- The clock reads the start of 1970, in UTC.
print(`os.time(): {os.time()}`)
print(`os.date(): {os.date("%Y-%m-%d %H:%M:%S")}`)
print(`weekday: {os.date("*t").wday} of 7, where 1 is Sunday`)

-- `os.clock` does not advance, however much work the script does.
local start = os.clock()
local sum = 0
for i = 1, 100000 do
    sum += i
end
print(`elapsed: {os.clock() - start} s for a sum of {sum}`)

-- The generator starts from the same seed in each run, so these
-- numbers repeat. `math.randomseed` restarts it from a given seed.
local rolls = {}
for i = 1, 8 do
    rolls[i] = math.random(1, 6)
end
print(`dice: {table.concat(rolls, " ")}`)

-- 400 random points: the canvas shows the same picture in each run.
canvas.clear("#0c0e14")
for _ = 1, 400 do
    local x, y = math.random(8, 472), math.random(8, 352)
    local size = 1 + 4 * math.random() ^ 3
    local color = canvas.hsl(190 + 90 * math.random(), 0.6, 0.6)
    canvas.circle(x, y, size, color)
end
math.randomseed(7)
local first = math.random(1, 100)
math.randomseed(7)
print(`seed 7 twice: {first} and {math.random(1, 100)}`)
return sum
