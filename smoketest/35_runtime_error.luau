-- The gas budget stops a runaway loop; its traceback frame shows the line in
-- the editor.
eguidev.fixture("example.runaway-loop")

local status = eguidev.widget("output.status"):expect({ value = "Run 1 · failed" })
assert(status ~= nil)
local output = eguidev.widget("output.text"):expect({ value_text_contains = "error: " })
assert(output ~= nil)
assert(
    string.find(output.value_text, "counting to 10 in steps of 2...", 1, true) == 1,
    "the output should keep what the run printed before the error"
)
-- The message names the module as the traceback does. Ruau reports the frame
-- of a budget failure one line away from the message, so the lines may differ.
assert(
    string.match(output.value_text, "\nerror: main%.luau:%d+: instruction budget exhausted$") ~= nil,
    "the error should name main.luau and the gas budget, got " .. output.value_text
)
local stats = eguidev.widget("output.stats"):expect({ value_text_contains = "50,000,000 of 50,000,000 gas" })
assert(stats ~= nil)

local frame = eguidev.widget("output.frame.0"):expect({ role = "link", visible = true, covered = false })
assert(frame ~= nil)
local label = frame.label or ""
local line = string.match(label, "main%.luau:(%d+)")
assert(line ~= nil, "the frame should name a line of main.luau, got " .. label)

eguidev.widget("status.cursor"):expect({ present = false })
eguidev.widget("output.frame.0"):click()
local cursor = eguidev.widget("status.cursor"):expect({ value = "Ln " .. line .. ", Col 1" })
assert(cursor ~= nil)
eguidev.widget("editor.source"):expect({ focused = true })

return {
    status = status.value_text,
    output = output.value_text,
    frame = label,
    cursor = cursor.value_text,
}
