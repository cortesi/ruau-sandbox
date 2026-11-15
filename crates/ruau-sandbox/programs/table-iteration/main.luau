--!strict
-- A loop over a record table: a table with named fields and no indexer.
--
-- Upstream Luau refuses this loop in strict mode, with "Cannot iterate
-- over a table without indexer". Ruau accepts it on purpose: at runtime
-- the loop visits each field, so the program is correct. See the list
-- of divergences:
-- https://github.com/cortesi/ruau/blob/main/docs/divergences.md

local stock = { apples = 12, pears = 7, plums = 30 }
local colors = {
    apples = "#e06c75", pears = "#b5c95a", plums = "#a77bd6",
}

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

-- The key type is precise, so a key can index `stock` again, and any
-- other table with the same fields. Each entry gets a bar.
table.sort(names)
canvas.clear("#0c0e14")
for index, fruit in names do
    local y = 50 + 60 * index
    local count = stock[fruit]
    canvas.text(40, y + 8, fruit, "#8a93a5", 14)
    canvas.rect(110, y, count * 8, 30, colors[fruit])
    canvas.text(118 + count * 8, y + 8, tostring(count), "#eaedf3", 14)
    print(string.format("%-6s %3d", fruit, count))
end
print(string.format("%-6s %3d", "total", total))
return total
