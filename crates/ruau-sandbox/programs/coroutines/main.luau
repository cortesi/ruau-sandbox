--!strict
-- A coroutine is a function that can pause with `coroutine.yield` and
-- resume later. `coroutine.wrap` turns one into a generator: each call
-- runs it to its next yield and returns the yielded value.

type Tree = { value: number, left: Tree?, right: Tree? }

-- Yields the values of `tree` in order, and pauses at each one.
local function walk(tree: Tree?)
    if tree then
        walk(tree.left)
        coroutine.yield(tree.value)
        walk(tree.right)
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

local root: Tree? = nil
for _, value in { 50, 30, 70, 20, 40, 60, 80, 35 } do
    root = insert(root, value)
end

-- A generator is lazy: it walks only as far as its caller asks.
local take = coroutine.wrap(function()
    walk(root)
end)
print("three smallest:", take(), take(), take())

-- A loop calls a new generator until it returns `nil`.
local sorted = {}
for value in coroutine.wrap(function()
    walk(root)
end) do
    table.insert(sorted, value)
end
print(table.concat(sorted, " "))
return #sorted
