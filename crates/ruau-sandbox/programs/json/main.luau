--!strict
-- `json` is a host module: Rust code with a typed Luau declaration.
-- A JSON value has the type `JsonValue`, and each getter returns an
-- optional value.

-- Serialize a value built from Luau tables. `json.null` stands for
-- `null`, since a `nil` field is no field at all. Keys come out sorted.
local order = {
    id = 1042,
    customer = "Ada",
    paid = false,
    note = json.null,
    items = {
        { sku = "pen", quantity = 3, price = 1.25 },
        { sku = "pad", quantity = 1, price = 4.5 },
    },
}
local text = json.serialize(order)
print(text)

-- Deserialize a document. A getter takes a path, in which array
-- indexes start at 1. It returns `nil` where the path leads to no
-- value of its type.
local doc = json.deserialize([[{
    "name": "ruau",
    "tags": ["luau", "rust", "sandbox"],
    "stats": { "stars": 120, "open": true }
}]])
local name = json.get_string(doc, { "name" }) or "unnamed"
local tag = json.get_string(doc, { "tags", 2 })
local forks = json.get_number(doc, { "stats", "forks" })
print(`{name}: second tag {tag}, forks {forks}`)

-- Hover `stars`: `nil | number`. Arithmetic needs a test for `nil`.
local stars = json.get_number(doc, { "stats", "stars" })
if stars then
    print(`{stars} stars, {stars // 12} dozen`)
end

-- A round trip: deserialize the text from above, and total its items.
local copy = json.deserialize(text)
local items = json.get_array(copy, { "items" }) or {}
local total = 0
for i = 1, #items do
    local quantity = json.get_number(items, { i, "quantity" }) or 0
    total += quantity * (json.get_number(items, { i, "price" }) or 0)
end
-- The second argument, `true`, asks for indented output.
print(json.serialize({ items = #items, total = total }, true))
return total
