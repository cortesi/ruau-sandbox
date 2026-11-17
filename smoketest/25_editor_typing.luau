-- Keyboard input into the editor updates the source, the check, and the cursor.
eguidev.fixture("sandbox.default")

local editor = eguidev.widget("editor.source")
local typed = table.concat({
    "--!strict",
    "local function double(n: number): number",
    "    return n * 2",
    "end",
    "print(`typed = {double(4)}`)",
}, "\n")
editor:type_text(typed, { clear = true })
editor:expect({ value = typed, focused = true })
eguidev.widget("status.check"):expect({ value = "No problems" })
eguidev.widget("status.cursor"):expect({ value = "Ln 5, Col 29" })
eguidev.widget("examples.menu"):expect({ label = "Welcome" })
eguidev.widget("examples.edited"):expect({ visible = true })

eguidev.widget("action.play"):click()
local output = eguidev.widget("output.text"):expect({ value = "typed = 8" })
assert(output ~= nil)

-- More typing at the cursor adds an error, and the check follows.
editor:type_text("\nprint(missing)")
editor:expect({ value = typed .. "\nprint(missing)" })
local check = eguidev.widget("status.check"):expect({ value = "1 error" })
assert(check ~= nil)
local cursor = eguidev.widget("status.cursor"):expect({ value = "Ln 6, Col 15" })
assert(cursor ~= nil)
eguidev.widget("output.stale"):expect({ visible = true })

return {
    output = output.value_text,
    check = check.value_text,
    cursor = cursor.value_text,
}
