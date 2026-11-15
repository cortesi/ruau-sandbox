-- The welcome example prints, returns, and draws; a second run counts up.
eguidev.fixture("sandbox.default")

local output = eguidev.widget("output.text"):expect({ value = "drew 700 seeds\nreturn 700" })
assert(output ~= nil)

local canvas = eguidev.widget("output.canvas"):expect({ role = "image", visible = true })
assert(canvas ~= nil)
local commands = canvas.value
assert(type(commands) == "number" and commands > 0, "the canvas should hold drawing commands")

local stats = eguidev.widget("output.stats"):expect({ visible = true })
assert(stats ~= nil)
assert(
    string.match(stats.value_text, "^[%d,]+ of 50,000,000 gas · peak [%d.]+ [KM]iB · [%d.]+ [mµ]s$") ~= nil,
    "the stats should give gas, memory, and time, got " .. stats.value_text
)

eguidev.widget("action.run"):click()
local status = eguidev.widget("output.status"):expect({ value = "Run 2 · ok" })
assert(status ~= nil)
eguidev.widget("output.text"):expect({ value = output.value_text })
eguidev.widget("output.canvas"):expect({ value = commands })
eguidev.widget("output.stale"):expect({ present = false })

return {
    status = status.value_text,
    output = output.value_text,
    canvas_commands = commands,
    stats = stats.value_text,
}
