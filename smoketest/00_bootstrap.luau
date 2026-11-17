-- The app registers its fixtures, and opens with the welcome example checked
-- clean and already run.
eguidev.fixture("sandbox.default")

local names: { [string]: boolean } = {}
local example_fixtures = 0
for _, fixture in eguidev.fixtures() do
    names[fixture.name] = true
    if string.sub(fixture.name, 1, 8) == "example." then
        example_fixtures += 1
    end
end
for _, name in { "sandbox.default", "sandbox.error", "example.welcome", "example.modules" } do
    assert(names[name], "fixture " .. name .. " should be registered")
end

local title = eguidev.widget("app.title.ruau"):expect({ role = "link" })
assert(title ~= nil)
assert(
    title.value_text == "https://github.com/cortesi/ruau",
    "the Ruau title should link to the Ruau repository, got " .. title.value_text
)
eguidev.widget("link.repo"):expect({ role = "link", value = "https://github.com/cortesi/ruau" })

eguidev.widget("examples.menu"):expect({ label = "Welcome" })
eguidev.widget("examples.edited"):expect({ present = false })
eguidev.widget("editor.tab.main"):expect({ selected = true })
eguidev.widget("editor.tab.remove"):expect({ present = false })
local editor = eguidev.widget("editor.source"):expect({
    role = "text_edit",
    value_text_contains = "local GOLDEN_ANGLE",
})
assert(editor ~= nil)
assert(editor.multiline == true, "the source editor should be multiline")

local check = eguidev.widget("status.check"):expect({ value = "No problems" })
assert(check ~= nil)
eguidev.widget("tab.output"):expect({ selected = true })
-- The welcome example animates, and an animation starts paused under
-- automation: the play button resumes it.
local status = eguidev.widget("action.play"):expect({ label = "Resume" })
assert(status ~= nil)
eguidev.widget("action.restart"):expect({ visible = true })
eguidev.widget("output.status"):expect({ present = false })
eguidev.widget("output.stale"):expect({ present = false })
eguidev.widget("output.empty"):expect({ present = false })

return {
    fixtures = example_fixtures,
    check = check.value_text,
    play = status.label,
}
