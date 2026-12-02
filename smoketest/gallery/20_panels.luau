--!strict

-- The panels beside the editor: problems, bytecode, gas, and the host API.
local gallery = require("edev/gallery")

-- A fixture param that hides the wall-clock times of the check and of a run,
-- so that each capture shows the same text.
local TIMELESS = { times = false }

return gallery.pages({
    {
        id = "problems",
        group = "Panels",
        title = "Problems",
        caption = "The example with deliberate type errors: the checker lists each problem, and the editor marks its line.",
        tags = { "error", "checker" },
        fixture = "sandbox.error",
        params = TIMELESS,
        marker = "problems.0",
        check = function()
            eguidev.widget("tab.problems"):expect({ selected = true })
        end,
    },
    {
        id = "bytecode",
        group = "Panels",
        title = "Bytecode",
        caption = "The bytecode listing of the welcome example at optimization level 1.",
        tags = { "bytecode" },
        fixture = "sandbox.default",
        params = TIMELESS,
        prepare = function()
            eguidev.widget("tab.bytecode"):click()
        end,
        marker = "bytecode.text",
        check = function()
            eguidev.widget("tab.bytecode"):expect({ selected = true })
            eguidev.widget("bytecode.level.1"):expect({ selected = true })
            eguidev.widget("bytecode.text"):expect({ value_text_contains = "bytecode v" })
        end,
    },
    {
        id = "gas",
        group = "Panels",
        title = "Gas profile",
        caption = "The gas of the last run by source line, most expensive first, against the budget.",
        tags = { "gas" },
        fixture = "example.gas-profile",
        params = TIMELESS,
        prepare = function()
            eguidev.widget("tab.gas"):click()
        end,
        marker = "gas.row.0",
        check = function()
            eguidev.widget("tab.gas"):expect({ selected = true })
            eguidev.widget("gas.budget"):expect({ role = "progress_bar" })
        end,
    },
    {
        id = "host-api",
        group = "Panels",
        title = "Host API",
        caption = "The declaration of the `canvas` host module.",
        tags = { "api" },
        fixture = "sandbox.default",
        params = TIMELESS,
        prepare = function()
            eguidev.widget("tab.api"):click()
        end,
        marker = "api.declaration",
        check = function()
            eguidev.widget("tab.api"):expect({ selected = true })
            eguidev.widget("api.declaration"):expect({
                label = "canvas",
                value_text_contains = "declare canvas: {",
            })
        end,
    },
})
