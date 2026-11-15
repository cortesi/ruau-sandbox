-- The divider resizes the panes, within the smallest width of each pane.
local vp = eguidev.root
local MIN_EDITOR = 260
local MIN_RESULTS = 380
local DIVIDER = 12

eguidev.fixture("sandbox.default")
vp:resize({ inner_size = { x = 1280, y = 800 } })
vp:wait_capture()

local toolbar = eguidev.widget("app.toolbar"):state()
assert(toolbar ~= nil)
local left_edge = toolbar.rect.min.x
local right_edge = toolbar.rect.max.x
local divider = eguidev.widget("layout.divider")

-- The widths of the panes, from the position of the divider.
local function widths(): (number, number)
    local state = divider:state()
    assert(state ~= nil)
    return state.rect.min.x - left_edge, right_edge - state.rect.max.x
end

local function drag_to(x: number)
    local state = divider:state()
    assert(state ~= nil)
    divider:drag_to({ x = x, y = (state.rect.min.y + state.rect.max.y) / 2 })
end

local function describe(found: { LayoutIssue }): string
    local lines: { string } = {}
    for _, issue in found do
        table.insert(lines, issue.kind .. " [" .. table.concat(issue.widgets, ", ") .. "]: " .. issue.message)
    end
    return table.concat(lines, "\n")
end

local function near(value: number, expected: number): boolean
    return math.abs(value - expected) <= 1
end

eguidev.widget("layout.divider"):expect({ role = "separator" })
drag_to((left_edge + right_edge) / 2)
local even_left, even_right = widths()
assert(near(even_left, even_right), "the panes should start even")
assert(near(even_left + even_right + DIVIDER, right_edge - left_edge), "the panes should fill the workspace")

drag_to((left_edge + right_edge) / 2 + 150)
local wider_left = widths()
assert(near(wider_left, even_left + 150), "the editor pane should follow the divider, got " .. tostring(wider_left))
local editor = eguidev.widget("editor.scroll"):state()
assert(editor ~= nil)
assert(near(editor.rect.max.x - editor.rect.min.x, wider_left), "the editor should fill its pane")

drag_to(right_edge + 10)
local _, smallest_results = widths()
assert(near(smallest_results, MIN_RESULTS), "the results pane should keep 380 points, got " .. tostring(smallest_results))
local issues = vp:layout_issues()
assert(#issues == 0, "the narrowest results pane should be layout-clean:\n" .. describe(issues))

drag_to(2)
local smallest_editor = widths()
assert(near(smallest_editor, MIN_EDITOR), "the editor pane should keep 260 points, got " .. tostring(smallest_editor))
issues = vp:layout_issues()
assert(#issues == 0, "the narrowest editor pane should be layout-clean:\n" .. describe(issues))

drag_to((left_edge + right_edge) / 2)
local restored_left, restored_right = widths()
assert(near(restored_left, restored_right), "the divider should return to the middle")
issues = vp:layout_issues()
assert(#issues == 0, "the even split should be layout-clean:\n" .. describe(issues))

return {
    even = even_left,
    wider = wider_left,
    smallest_editor = smallest_editor,
    smallest_results = smallest_results,
}
