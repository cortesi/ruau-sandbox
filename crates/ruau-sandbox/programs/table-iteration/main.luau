--!strict
-- A loop over a record table: a table with named fields and no indexer.
--
-- Upstream Luau refuses this loop in strict mode, with "Cannot iterate
-- over a table without indexer". Ruau accepts it on purpose: at runtime
-- the loop visits each field, so the program is correct. See the list
-- of divergences:
-- https://github.com/cortesi/ruau/blob/main/docs/divergences.md

local stock = { apples = 12, pears = 7, plums = 30 }

-- Hover `fruit`: `"apples" | "pears" | "plums"`, the union of the
-- field names. Hover `count`: `number`, the union of the field types.
-- Write each field before the loop: Ruau refuses a loop over a table
-- that gets a new field later, since its types would miss that field.
local names = {}
local total = 0
for fruit, count in stock do
    table.insert(names, fruit)
    total += count
end

-- The key type is precise, so a key can index the table again.
table.sort(names)
for _, fruit in names do
    print(string.format("%-6s %3d", fruit, stock[fruit]))
end
print(string.format("%-6s %3d", "total", total))
return total
