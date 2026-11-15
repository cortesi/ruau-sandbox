--!strict
-- The string library: formatting, patterns, and interpolation.

local log = [[
2026-03-01 12:04 GET /index.html 200 5120
2026-03-01 12:05 GET /missing 404 312
2026-03-01 12:09 POST /api/login 200 88
2026-03-01 12:11 GET /style.css 200 2048
]]

-- `gmatch` returns an iterator over each match. Each capture in
-- parentheses becomes one loop variable, as a string.
local bytes = 0
local errors = 0
local pattern = "(%u+) (%S+) (%d+) (%d+)"
for method, path, status, size in log:gmatch(pattern) do
    local n = tonumber(size) or 0
    bytes += n
    if status ~= "200" then
        errors += 1
    end
    -- `%-5s` pads on the right, `%6d` on the left.
    print(string.format("%-5s %-12s %6d", method, path, n))
end

-- Backticks interpolate an expression in braces.
local kib = string.format("%.1f", bytes / 1024)
print(`{errors} error(s), {bytes} bytes, {kib} KiB`)

-- `gsub` replaces each match. A function can compute the replacement.
local template = "Hello $name, you have $count new messages."
local values: { [string]: string } = { name = "Ada", count = "3" }
local message = template:gsub("%$(%a+)", function(key: string): string?
    return values[key]
end)
print(message)

-- `split`, `upper`, and `rep` do common tasks without a pattern.
local words = string.split("luau,is,typed", ",")
print(string.upper(table.concat(words, " ")), string.rep("=", 6))
return message
