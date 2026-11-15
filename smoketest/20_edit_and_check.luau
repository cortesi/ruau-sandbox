-- A replaced source checks live: a valid program runs and prints, and a broken
-- one shows its problems without a run.
eguidev.fixture("sandbox.default")

local editor = eguidev.widget("editor.source")
local plain_tab = eguidev.widget("tab.problems"):expect({ selected = false })
assert(plain_tab ~= nil)
assert(plain_tab.value == nil, "the Problems tab should have no badge, got " .. plain_tab.value_text)

local valid = table.concat({
    "--!strict",
    "local function add(left: number, right: number): number",
    "    return left + right",
    "end",
    "",
    "print(`value = {add(10, 5)}`)",
}, "\n")
editor:set_value(valid)
editor:expect({ value = valid })
eguidev.widget("examples.current"):expect({ value = "Welcome (edited)" })
eguidev.widget("output.stale"):expect({ visible = true })
eguidev.widget("status.check"):expect({ value = "No problems" })

eguidev.widget("action.run"):click()
eguidev.widget("output.status"):expect({ value = "Run 2 · ok" })
local output = eguidev.widget("output.text"):expect({ value = "value = 15" })
assert(output ~= nil)
eguidev.widget("output.stale"):expect({ present = false })
eguidev.widget("output.canvas"):expect({ present = false })

local broken = table.concat({
    "--!strict",
    "local total: number = \"ten\"",
    "print(missing)",
}, "\n")
editor:set_value(broken)
local check = eguidev.widget("status.check"):expect({ value = "2 errors" })
assert(check ~= nil)
-- The checker runs on each edit; the program does not run.
eguidev.widget("tab.output"):expect({ selected = true })
eguidev.widget("output.status"):expect({ value = "Run 2 · ok" })
eguidev.widget("output.stale"):expect({ visible = true })

-- The Problems tab shows the count in a badge.
local badge = eguidev.widget("tab.problems"):expect({ value = "2" })
assert(badge ~= nil)

eguidev.widget("tab.problems"):click()
eguidev.widget("tab.problems"):expect({ selected = true })
eguidev.widget("problems.0.severity"):expect({ value = "error" })
eguidev.widget("problems.0.location"):expect({ value = "main.luau:2:23" })
local first = eguidev.widget("problems.0.message"):expect({ value_text_contains = "\"ten\"" })
assert(first ~= nil)
eguidev.widget("problems.1.severity"):expect({ value = "error" })
eguidev.widget("problems.1.location"):expect({ value = "main.luau:3:7" })
eguidev.widget("problems.1.category"):expect({ value = "unknown-symbol" })
local second = eguidev.widget("problems.1.message"):expect({ value = "Unknown symbol 'missing'" })
assert(second ~= nil)
eguidev.widget("problems.2"):expect({ present = false })

-- A card shows its line in the editor.
eguidev.widget("problems.1"):click()
local cursor = eguidev.widget("status.cursor"):expect({ value = "Ln 3, Col 1" })
assert(cursor ~= nil)

-- Fixing the source clears the problems.
editor:set_value(valid)
eguidev.widget("status.check"):expect({ value = "No problems" })
eguidev.widget("problems.empty"):expect({ visible = true })
eguidev.widget("tab.problems"):wait(function(state)
    return state ~= nil and state.value == nil
end)

return {
    output = output.value_text,
    check = check.value_text,
    problems = { first.value_text, second.value_text },
    badge = badge.value_text,
    cursor = cursor.value_text,
}
