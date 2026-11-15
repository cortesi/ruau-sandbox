--!strict
-- The host also gives each run a memory budget, 32 MiB in this
-- sandbox. Each allocation counts against it. When the garbage
-- collector cannot free enough, the VM ends the script with an error.

-- A cache that never forgets: each entry is a new array of 1024
-- numbers, and the table keeps each one alive.
local cache: { { number } } = {}
for i = 1, math.huge do
    cache[i] = table.create(1024, i)
    if i % 128 == 0 then
        -- `collectgarbage("count")` is the size of the heap in KiB.
        local mib = collectgarbage("count") / 1024
        print(string.format("%4d entries, heap %4.1f MiB", i, mib))
    end
end
