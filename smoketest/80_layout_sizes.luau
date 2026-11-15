-- The window lays out without issues at each supported size, and the examples
-- menu fits in it.
local vp = eguidev.root

local function describe(issues: { LayoutIssue }): string
    local lines: { string } = {}
    for _, issue in issues do
        table.insert(lines, issue.kind .. " [" .. table.concat(issue.widgets, ", ") .. "]: " .. issue.message)
    end
    return table.concat(lines, "\n")
end

-- Drags the divider so that the editor pane takes `ratio` of the workspace.
local function split(ratio: number)
    local toolbar = eguidev.widget("app.toolbar"):state()
    local divider = eguidev.widget("layout.divider"):state()
    assert(toolbar ~= nil and divider ~= nil)
    eguidev.widget("layout.divider"):drag_to({
        x = toolbar.rect.min.x + (toolbar.rect.max.x - toolbar.rect.min.x) * ratio,
        y = (divider.rect.min.y + divider.rect.max.y) / 2,
    })
end

-- Checks that the examples menu fits in the window. Returns the problems.
local function check_menu(label: string, size: Vec): { string }
    local problems: { string } = {}
    eguidev.widget("examples.menu"):click()
    local popup = eguidev.widget("examples.menu.menu"):expect({ visible = true })
    assert(popup ~= nil)
    if popup.rect.min.x < 0 or popup.rect.min.y < 0 or popup.rect.max.x > size.x or popup.rect.max.y > size.y then
        table.insert(problems, "the examples menu does not fit in the window at " .. label)
    end
    local issues = vp:layout_issues()
    if #issues > 0 then
        table.insert(problems, "the open menu has layout issues at " .. label .. ":\n" .. describe(issues))
    end
    vp:dismiss_popups()
    eguidev.widget("examples.menu.menu"):expect({ present = false })
    return problems
end

-- Each size is checked, and the window is restored, before a problem fails
-- the script, so that a failure does not leave the window small.
eguidev.fixture("sandbox.default")
local problems: { string } = {}
local summary: { [string]: number } = {}
for _, size in { { x = 1280, y = 800 }, { x = 900, y = 620 }, { x = 700, y = 480 } } do
    local label = tostring(size.x) .. "x" .. tostring(size.y)
    vp:resize({ inner_size = size })
    vp:wait(function(state)
        return state ~= nil and state.inner_size.x == size.x and state.inner_size.y == size.y
    end)
    vp:wait_capture()
    split(0.5)
    local issues = vp:layout_issues()
    summary[label] = #issues
    if #issues > 0 then
        table.insert(problems, "layout issues at " .. label .. ":\n" .. describe(issues))
    end
    for _, problem in check_menu(label, size) do
        table.insert(problems, problem)
    end
end

vp:resize({ inner_size = { x = 1280, y = 800 } })
vp:wait_capture()
split(0.5)

assert(#problems == 0, table.concat(problems, "\n"))
return summary
