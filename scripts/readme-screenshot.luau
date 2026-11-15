eguidev.fixture("sandbox.default")
local viewport = eguidev.root

viewport:resize({ inner_size = { x = 1280, y = 800 } })
viewport:wait_capture()

local output = eguidev.widget("output.text"):expect({ value_text_contains = "drew 700 seeds" })
assert(output ~= nil, "the welcome example should have run")
local canvas = eguidev.widget("output.canvas"):expect({ visible = true })
assert(canvas ~= nil, "the welcome example should have drawn")

local layout_issues = viewport:layout_issues()
assert(#layout_issues == 0, "the README screenshot should have no layout issue")

return {
    output = output.value_text,
    screenshot = viewport:screenshot(),
}
