--!strict
-- The host also gives each run a memory budget, 32 MiB in this
-- sandbox. Each allocation counts against it. When the garbage
-- collector cannot free enough, the VM ends the script with an error.

-- The chart: a bar for the heap after each 4,096 entries, under a
-- line at the budget. The bars stay on the canvas after the error.
local BOTTOM, PER_MIB = 330, 9
local LIMIT = BOTTOM - 32 * PER_MIB
canvas.clear("#0c0e14")
canvas.line(30, LIMIT, 450, LIMIT, "#ff7a7a", 1)
canvas.text(30, LIMIT - 18, "budget, 32 MiB", "#ff7a7a", 12)

-- A cache that never forgets: each entry is a new record, and the
-- table keeps each one alive.
local cache = {}
for i = 1, math.huge do
    cache[i] = { id = i, score = i % 100 }
    if i % 4096 == 0 then
        -- `collectgarbage("count")` is the size of the heap in KiB.
        local mib = collectgarbage("count") / 1024
        local x, height = 30 + (i // 4096 - 1) * 18, mib * PER_MIB
        canvas.rect(x, BOTTOM - height, 14, height, "#82aaff")
        if i % 16384 == 0 then
            print(string.format("%6d entries, heap %4.1f MiB", i, mib))
        end
    end
end
