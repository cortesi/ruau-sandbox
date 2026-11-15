--!strict
-- A coroutine is a function that can pause with `coroutine.yield` and
-- resume later. `coroutine.wrap` turns one into a generator: each call
-- runs it to its next yield and returns the yielded values.

type Tree = { value: number, left: Tree?, right: Tree? }

-- Yields each node of `tree` in order, with its depth.
local function walk(tree: Tree?, depth: number)
    if tree then
        walk(tree.left, depth + 1)
        coroutine.yield(tree, depth)
        walk(tree.right, depth + 1)
    end
end

local function insert(tree: Tree?, value: number): Tree
    if not tree then
        return { value = value }
    elseif value < tree.value then
        tree.left = insert(tree.left, value)
    else
        tree.right = insert(tree.right, value)
    end
    return tree
end

local root = insert(nil, 50)
for _, value in { 30, 70, 20, 40, 60, 80, 35, 65, 90 } do
    insert(root, value)
end

-- A generator is lazy: it walks only as far as its caller asks.
local take: () -> Tree = coroutine.wrap(function()
    walk(root, 0)
end)
local a, b, c = take(), take(), take()
print("three smallest:", a.value, b.value, c.value)

-- A loop calls a new generator until it returns `nil`, and draws each
-- node that it yields: the order sets the column, the depth the row.
-- The nodes that the lazy generator reached above are gold.
canvas.clear("#0c0e14")
local column = 0
for node: Tree, depth: number in coroutine.wrap(function()
    walk(root, 0)
end) do
    column += 1
    local x, y = 20 + 40 * column, 60 + 70 * depth
    local color = if node.value <= c.value then "#f2c466" else "#82aaff"
    canvas.circle(x, y, 15, "#161b27")
    canvas.ring(x, y, 15, color, 2)
    canvas.text(x - 8, y - 7, tostring(node.value), color, 13)
end
return column
