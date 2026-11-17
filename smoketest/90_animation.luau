-- A script that calls `canvas.animate` is called once for each frame, from
-- the gas of its run. Under automation an animation starts paused.
eguidev.fixture("sandbox.default")
local viewport = eguidev.root

local source = table.concat({
    "--!strict",
    "local frames = 0",
    "canvas.animate(function(time: number, delta: number)",
    "    frames += 1",
    "    canvas.clear()",
    "    for i = 1, 200 do",
    "        canvas.circle(i * 2, 100 + 50 * math.sin(time + i / 20), 2)",
    "    end",
    "    print(`frame {frames}`)",
    "end)",
    "print(\"started\")",
}, "\n")
eguidev.widget("editor.source"):set_value(source)

-- Lower the budget, so that the animation spends it within the test.
eguidev.widget("tab.gas"):click()
eguidev.widget("gas.limit"):set_value(0)
eguidev.widget("tab.output"):click()

local status = eguidev.widget("output.status")
local play = eguidev.widget("action.play")
local paused = play:expect({ label = "Resume" })
assert(paused ~= nil, "an animation should start paused under automation")
eguidev.widget("animation.step"):expect({ enabled = true })
local output = eguidev.widget("output.text"):expect({ value_text = "started" })
assert(output ~= nil)

-- Each step runs one frame: the script state and the canvas move on.
eguidev.widget("animation.step"):click()
eguidev.widget("animation.step"):click()
local stepped = eguidev.widget("output.text"):expect({ value_text_contains = "frame 2" })
assert(stepped ~= nil)
local canvas = eguidev.widget("output.canvas"):expect({ value = 201 })
assert(canvas ~= nil, "a frame clears the canvas and draws 200 circles")
-- An animated run shows its gas as a meter toward its budget, not as text
-- that changes with each frame.
eguidev.widget("output.stats"):expect({ present = false })
local budget = eguidev.widget("output.gas_budget"):expect({ value_text = "100,000" })
assert(budget ~= nil)
local meter = eguidev.widget("output.gas_meter"):state()
assert(meter ~= nil)
local filled = meter.value
assert(type(filled) == "number" and filled > 0 and filled < 1, "two frames fill part of the meter")

-- Playing spends the budget, and the animation then waits for more gas.
play:click()
play:expect({ label = "Pause" })
eguidev.widget("animation.step"):expect({ enabled = false })
local spent = status:wait({ value = "Out of gas" }, { timeout_ms = 30000 })
assert(spent ~= nil, "the animation should stop when its budget is spent")
local at_limit = eguidev.widget("output.gas_meter"):expect({ value = 1 })
assert(at_limit ~= nil, "a spent budget fills the meter")
-- The controls of the animation stay in place, but take no input until the
-- run has gas again.
play:expect({ enabled = false })
eguidev.widget("animation.step"):expect({ enabled = false })

-- More gas plays it on. Under automation it waits for a step.
eguidev.widget("animation.add_gas"):click()
local topped_up = eguidev.widget("output.gas_budget"):expect({ value_text = "200,000" })
assert(topped_up ~= nil)
local half = eguidev.widget("output.gas_meter"):state()
assert(half ~= nil)
assert(half.value == 0.5, "the spent gas is half of the new budget")
eguidev.widget("animation.step"):click()
local resumed = play:expect({ label = "Resume" })
assert(resumed ~= nil)

-- A failing frame ends the animation.
eguidev.widget("editor.source"):set_value(table.concat({
    "--!strict",
    "canvas.animate(function(time: number, delta: number)",
    "    error(\"boom\")",
    "end)",
}, "\n"))
-- After an edit, the play button runs the edited program.
play:expect({ label = "Run" })
play:click()
eguidev.widget("animation.step"):click()
local failed = status:expect({ value = "Failed" })
assert(failed ~= nil)
local message = eguidev.widget("output.text"):expect({ value_text_contains = "main.luau:3: boom" })
assert(message ~= nil)
eguidev.widget("animation.step"):wait({ present = false })

-- Restore the budget for the scripts that follow.
eguidev.widget("tab.gas"):click()
eguidev.widget("gas.limit"):set_value(3)

return {
    filled_after_two_frames = filled,
    topped_up = topped_up.value_text,
}
