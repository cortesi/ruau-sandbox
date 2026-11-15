-- The Host API tab shows the declaration of each host module.
eguidev.fixture("sandbox.default")

eguidev.widget("tab.api"):click()
eguidev.widget("tab.api"):expect({ selected = true })
eguidev.widget("api.module.canvas"):expect({ role = "selectable", selected = true })
eguidev.widget("api.module.json"):expect({ role = "selectable", selected = false })
local canvas = eguidev.widget("api.declaration"):expect({
    visible = true,
    label = "canvas",
    value_text_contains = "declare canvas: {",
})
assert(canvas ~= nil)

eguidev.widget("api.module.json"):click()
eguidev.widget("api.module.json"):expect({ selected = true })
eguidev.widget("api.module.canvas"):expect({ selected = false })
local json = eguidev.widget("api.declaration"):expect({
    visible = true,
    label = "json",
    value_text_contains = "declare class JsonNull",
})
assert(json ~= nil)
assert(
    string.find(json.value_text, "declare canvas", 1, true) == nil,
    "the json declaration should replace the canvas declaration"
)

eguidev.widget("api.module.canvas"):click()
eguidev.widget("api.declaration"):expect({ label = "canvas", value = canvas.value_text })

return {
    canvas_len = string.len(canvas.value_text),
    json_len = string.len(json.value_text),
}
