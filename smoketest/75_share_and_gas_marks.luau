-- The gas marks in the gutter have a legend and a tooltip, and the share
-- button copies a link.
eguidev.fixture("sandbox.default")
local viewport = eguidev.root
viewport:resize({ inner_size = { x = 1280, y = 800 } })
viewport:wait_capture()

-- The legend is shown while the marks belong to the sources in the editor.
local legend = eguidev.widget("editor.gas_legend"):expect({ visible = true })
assert(legend ~= nil, "the gas legend should be visible after a run")

-- The gutter of a line that spent gas says how much. Line 24 of the welcome
-- example is in the loop that places the seeds.
local editor = eguidev.widget("editor.source")
local state = editor:state()
assert(state ~= nil)
local measure = editor:text_measure()
local line_height = measure.line_height
local rect = state.interact_rect
editor:hover({
    position = {
        x = 10 / (rect.max.x - rect.min.x),
        y = (6 + 23.5 * line_height) / (rect.max.y - rect.min.y),
    },
    duration_ms = 300,
})
local gas_hover = eguidev.widget("editor.gas_hover"):expect({
    value_text_contains = "gas on this line in the last run",
})
assert(gas_hover ~= nil)

-- The legend opens the Gas tab.
eguidev.widget("editor.gas_legend"):click()
local gas_tab = eguidev.widget("tab.gas"):expect({ selected = true })
assert(gas_tab ~= nil, "the legend should open the Gas tab")

-- The share button reports what it did.
eguidev.widget("action.share"):click()
local notice = eguidev.widget("share.notice"):expect({ value_text = "Link copied" })
assert(notice ~= nil)

-- After an edit the marks no longer match the sources, so the legend goes.
editor:set_value("--!strict\nprint(1)\n")
eguidev.widget("editor.gas_legend"):wait({ present = false })

return {
    gas_hover = gas_hover.value_text,
    notice = notice.value_text,
}
