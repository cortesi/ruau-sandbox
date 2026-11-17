-- The Gas tab shows the gas of the last run, by source line, and a row shows
-- its line in the editor.
-- The number of the last run, which the app does not show.
local function run_number(): number
    return eguidev.diagnostic("sandbox.state").last_run.number
end

eguidev.fixture("example.gas-profile")

local stats = eguidev.widget("output.stats"):expect({ visible = true })
assert(stats ~= nil)
local spent = string.match(stats.value_text, "^([%d,]+ of [%d,]+ gas)")
assert(spent ~= nil, "the run stats should give the gas, got " .. stats.value_text)

eguidev.widget("tab.gas"):click()
eguidev.widget("tab.gas"):expect({ selected = true })
local total = eguidev.widget("gas.total"):expect({ value = spent })
assert(total ~= nil)
local budget = eguidev.widget("gas.budget"):expect({ role = "progress_bar" })
assert(budget ~= nil)
local fraction = budget.value
assert(
    type(fraction) == "number" and fraction > 0 and fraction < 1,
    "the budget meter should be partly filled, got " .. budget.value_text
)

local first = eguidev.widget("gas.row.0"):expect({ visible = true })
assert(first ~= nil)
local second = eguidev.widget("gas.row.1"):expect({ visible = true })
assert(second ~= nil)
local first_gas = first.value
local second_gas = second.value
assert(type(first_gas) == "number" and first_gas > 0, "a row should give its gas")
assert(
    type(second_gas) == "number" and second_gas <= first_gas,
    "rows should list the most expensive line first"
)
local label = first.label or ""
local line = string.match(label, "^main%.luau:(%d+)$")
assert(line ~= nil, "a row should name its line, got " .. label)

eguidev.widget("gas.row.0"):click()
local cursor = eguidev.widget("status.cursor"):expect({ value = "Ln " .. line .. ", Col 1" })
assert(cursor ~= nil)
eguidev.widget("tab.gas"):expect({ selected = true })

-- The budget selectors. The app keeps the budget when it loads an example, so
-- this script restores it.
local limit = eguidev.widget("gas.limit")
local limit_state = limit:expect({ role = "combo_box", value = 3 })
assert(limit_state ~= nil)
local options = limit_state.options or {}
assert(options[1] == "100,000 gas" and options[4] == "50,000,000 gas", "the gas budgets should be listed")
eguidev.widget("gas.memory"):expect({ role = "combo_box", value = 2 })

-- A lower budget runs the program again, which fails, and stays on this tab.
limit:set_value(0)
local low = eguidev.widget("gas.total"):expect({ value = "100,000 of 100,000 gas" })
assert(low ~= nil)
eguidev.widget("tab.gas"):expect({ selected = true })
eguidev.widget("tab.output"):click()
eguidev.widget("output.status"):expect({ value = "Failed" })
assert(run_number() == 2, "a new budget should run the program again")
local failure = eguidev.widget("output.text"):expect({ value_text_contains = "instruction budget exhausted" })
assert(failure ~= nil)

-- Restoring the budget gives an ok run.
eguidev.widget("tab.gas"):click()
limit:set_value(3)
eguidev.widget("gas.total"):expect({ value = spent })
eguidev.widget("tab.gas"):expect({ selected = true })
eguidev.widget("tab.output"):click()
local restored = eguidev.widget("output.status"):expect({ value = "Finished" })
assert(run_number() == 3, "a new budget should run the program again")
assert(restored ~= nil)

return {
    total = total.value_text,
    top_row = label,
    top_gas = first_gas,
    cursor = cursor.value_text,
    low_budget = failure.value_text,
    restored = restored.value_text,
}
