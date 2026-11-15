-- The examples menu lists each example and marks the current one; choosing one
-- loads it, runs it, and closes the menu.
eguidev.fixture("sandbox.default")
local vp = eguidev.root
vp:resize({ inner_size = { x = 1280, y = 800 } })
vp:wait_capture()

-- `EXAMPLES` in crates/ruau-sandbox/src/examples.rs holds 22 examples, and
-- each has an `example.<slug>` fixture.
local EXAMPLE_COUNT = 22
local slugs: { string } = {}
for _, fixture in eguidev.fixtures() do
    if string.sub(fixture.name, 1, 8) == "example." then
        table.insert(slugs, string.sub(fixture.name, 9))
    end
end
assert(#slugs == EXAMPLE_COUNT, "each example should have a fixture, found " .. tostring(#slugs))

local menu = eguidev.widget("examples.menu")
local first = eguidev.widget("examples.item.welcome")
menu:click()
first:scroll_into_view()
first:expect({ visible = true, selected = true })
local items = vp:widgets({ id_prefix = "examples.item." })
assert(#items == EXAMPLE_COUNT, "the menu should list each example, found " .. tostring(#items))
for _, slug in slugs do
    local expected = slug == "welcome"
    eguidev.widget("examples.item." .. slug):expect({ present = true, selected = expected })
end

-- The menu takes the height of the window below the top bar.
local popup = eguidev.widget("examples.menu.menu"):expect({ visible = true })
assert(popup ~= nil)
local scroll = eguidev.widget("examples.scroll"):expect({ role = "scroll_area" })
assert(scroll ~= nil and scroll.scroll_state ~= nil)
assert(popup.rect.max.y >= 800 - 40, "the menu should reach the bottom of the window")
assert(
    scroll.scroll_state.content_size.y > scroll.scroll_state.viewport_size.y,
    "the examples should overflow the menu at this size"
)

-- The last example is below the fold of the menu.
local last = eguidev.widget("examples.item.determinism")
last:expect({ visible = false })
last:scroll_into_view()
last:click()
first:expect({ present = false })
local current = eguidev.widget("examples.current"):expect({ value = "Determinism" })
assert(current ~= nil)
eguidev.widget("output.status"):expect({ value = "Run 1 · ok" })
eguidev.widget("status.check"):expect({ value = "No problems" })

-- An example with check errors opens on its problems; the menu marks the
-- example that is open.
menu:click()
last:scroll_into_view()
last:expect({ selected = true })
first:expect({ selected = false })
local type_errors = eguidev.widget("examples.item.type-errors")
type_errors:scroll_into_view()
type_errors:click()
first:expect({ present = false })
eguidev.widget("examples.current"):expect({ value = "Type errors" })
eguidev.widget("tab.problems"):expect({ selected = true })
local check = eguidev.widget("status.check"):expect({ value = "6 errors" })
assert(check ~= nil)

return {
    items = #items,
    menu_height = popup.rect.max.y - popup.rect.min.y,
    chosen = current.value_text,
    type_errors = check.value_text,
}
