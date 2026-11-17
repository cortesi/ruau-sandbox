-- Module tabs switch the editor between modules; a module can be added and
-- removed, and the entry module stays.
eguidev.fixture("example.modules")

local tabs = eguidev.root:widgets({ id_prefix = "editor.tab." })
local names: { string } = {}
for _, tab in tabs do
    local state = tab:state()
    if state ~= nil and state.selected ~= nil then
        table.insert(names, state.label or tab.id)
    end
end
table.sort(names)
assert(
    table.concat(names, ",") == "geometry.luau,main.luau,palette.luau",
    "the example should have three module tabs, got " .. table.concat(names, ",")
)

local editor = eguidev.widget("editor.source")
eguidev.widget("editor.tab.main"):expect({ selected = true })
editor:expect({ value_text_contains = "require(\"./geometry\")" })
eguidev.widget("editor.tab.remove"):expect({ present = false })

eguidev.widget("editor.tab.geometry"):click()
eguidev.widget("editor.tab.geometry"):expect({ selected = true })
eguidev.widget("editor.tab.main"):expect({ selected = false })
editor:expect({ value_text_contains = "export type Polygon" })
eguidev.widget("editor.tab.remove"):expect({ visible = true })

eguidev.widget("editor.tab.palette"):click()
eguidev.widget("editor.tab.palette"):expect({ selected = true })
local palette = editor:expect({ value_text_contains = "export type Swatch" })
assert(palette ~= nil)

eguidev.widget("editor.tab.add"):click()
eguidev.widget("editor.tab.module1"):expect({ selected = true, label = "module1.luau" })
editor:expect({ value_text_contains = "local module1 = {}" })
eguidev.widget("examples.menu"):expect({ label = "Modules" })
eguidev.widget("examples.edited"):expect({ visible = true })
eguidev.widget("status.check"):expect({ value = "No problems" })

eguidev.widget("editor.tab.remove"):click()
eguidev.widget("editor.tab.module1"):expect({ present = false })
eguidev.widget("editor.tab.palette"):expect({ selected = true })
editor:expect({ value = palette.value_text })

eguidev.widget("editor.tab.main"):click()
eguidev.widget("editor.tab.main"):expect({ selected = true })
eguidev.widget("editor.tab.remove"):expect({ present = false })
local main = editor:expect({ value_text_contains = "require(\"./palette\")" })
assert(main ~= nil)

return {
    tabs = names,
    main_len = string.len(main.value_text),
    palette_len = string.len(palette.value_text),
}
