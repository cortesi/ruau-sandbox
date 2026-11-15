-- The Bytecode tab lists the active module, and the listing follows the
-- optimization level.
eguidev.fixture("sandbox.default")

eguidev.widget("tab.bytecode"):click()
eguidev.widget("tab.bytecode"):expect({ selected = true })
eguidev.widget("bytecode.level.1"):expect({ role = "selectable", selected = true })
local level_one = eguidev.widget("bytecode.text"):expect({ value_text_contains = "bytecode v" })
assert(level_one ~= nil)
assert(
    string.find(level_one.value_text, "GOLDEN_ANGLE", 1, true) ~= nil
        or string.find(level_one.value_text, "sunflower", 1, true) ~= nil,
    "the listing should name the functions or locals of the module"
)

local listings: { [string]: string } = { ["1"] = level_one.value_text }
for _, level in { "0", "2" } do
    eguidev.widget("bytecode.level." .. level):click()
    eguidev.widget("bytecode.level." .. level):expect({ selected = true })
    local listing = eguidev.widget("bytecode.text"):wait(function(state)
        return state ~= nil and state.value_text ~= level_one.value_text
    end)
    assert(listing ~= nil, "the O" .. level .. " listing should differ from O1")
    listings[level] = listing.value_text
end
eguidev.widget("bytecode.level.1"):expect({ selected = false })
assert(listings["0"] ~= listings["2"], "the O0 and O2 listings should differ")

-- A module that does not compile shows the error in place of a listing.
eguidev.widget("editor.source"):set_value("local x = (")
local err = eguidev.widget("bytecode.error"):expect({ value_text_contains = "does not compile" })
assert(err ~= nil)
eguidev.widget("bytecode.text"):expect({ present = false })

return {
    o0 = string.len(listings["0"]),
    o1 = string.len(listings["1"]),
    o2 = string.len(listings["2"]),
    error = err.value_text,
}
