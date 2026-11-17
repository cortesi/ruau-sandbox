-- A run with check errors does not start: the app shows the Problems tab, and
-- the Output tab says that the run did not start.
-- The number of the last run, which the app does not show.
local function run_number(): number
    return eguidev.diagnostic("sandbox.state").last_run.number
end

eguidev.fixture("sandbox.error")

eguidev.widget("examples.menu"):expect({ label = "Type errors" })
local check = eguidev.widget("status.check"):expect({ value = "6 errors" })
assert(check ~= nil)
eguidev.widget("tab.problems"):expect({ selected = true, value = "6" })
eguidev.widget("problems.5"):expect({ present = true })
eguidev.widget("problems.6"):expect({ present = false })
local first = eguidev.widget("problems.0.location"):expect({ value = "main.luau:15:7" })
assert(first ~= nil)
eguidev.widget("problems.0.message"):expect({ value = "Unknown symbol 'orgin'" })

eguidev.widget("tab.output"):click()
eguidev.widget("output.status"):expect({ value = "Not run" })
eguidev.widget("output.text"):expect({ value_text_contains = "The run did not start" })
eguidev.widget("output.stats"):expect({ present = false })

eguidev.widget("action.play"):click()
assert(run_number() == 2, "play should try the run again")
eguidev.widget("tab.problems"):expect({ selected = true })
eguidev.widget("tab.output"):expect({ selected = false })
eguidev.widget("tab.output"):click()
local status = eguidev.widget("output.status"):expect({ value = "Not run" })
assert(status ~= nil)

return {
    check = check.value_text,
    first = first.value_text,
    status = status.value_text,
}
