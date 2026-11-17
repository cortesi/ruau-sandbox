-- The welcome example prints, returns, and draws; a second run counts up.
-- It animates, and an animation starts paused under automation, at its
-- frame 0.
-- The number of the last run, which the app does not show.
local function run_number(): number
    return eguidev.diagnostic("sandbox.state").last_run.number
end

eguidev.fixture("sandbox.default")

local output = eguidev.widget("output.text"):expect({ value = "drew 700 seeds\nreturn 700" })
assert(output ~= nil)

local canvas = eguidev.widget("output.canvas"):expect({ role = "image", visible = true })
assert(canvas ~= nil)
local commands = canvas.value
assert(type(commands) == "number" and commands > 0, "the canvas should hold drawing commands")

-- An animated run shows its gas as a meter toward its budget.
local budget = eguidev.widget("output.gas_budget"):expect({ value_text = "50,000,000" })
assert(budget ~= nil)
local meter = eguidev.widget("output.gas_meter"):expect({ visible = true })
assert(meter ~= nil)
eguidev.widget("output.stats"):expect({ present = false })

-- Restart runs the program again, from its start.
eguidev.widget("action.restart"):click()
assert(run_number() == 2, "restart should run the program again")
local status = eguidev.widget("action.play"):expect({ label = "Resume" })
assert(status ~= nil)
eguidev.widget("output.text"):expect({ value = output.value_text })
eguidev.widget("output.canvas"):expect({ value = commands })
eguidev.widget("output.stale"):expect({ present = false })

-- An example without an animation ends, and its stats give its time.
eguidev.fixture("example.plot")
local ended = eguidev.widget("output.status"):expect({ value = "Finished" })
assert(ended ~= nil)
local timed = eguidev.widget("output.stats"):expect({ visible = true })
assert(timed ~= nil)
assert(
    string.match(timed.value_text, "^[%d,]+ of 50,000,000 gas · peak [%d.]+ [KM]iB · [%d.]+ [mµ]s$") ~= nil,
    "the stats should give gas, memory, and time, got " .. timed.value_text
)
eguidev.widget("animation.step"):expect({ present = false })
eguidev.widget("action.restart"):expect({ present = false })
-- Its play button runs it again.
eguidev.widget("action.play"):expect({ label = "Run" })
eguidev.widget("action.play"):click()
assert(run_number() == 2, "play should run a program that ended")

return {
    play = status.label,
    output = output.value_text,
    canvas_commands = commands,
    stats = timed.value_text,
}
