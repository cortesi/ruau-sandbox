--!strict
-- A class in Luau is a table of methods, set as the `__index` field of
-- the metatable of each instance. `self` has the type of an instance.

local Account = {}
Account.__index = Account

type Fields = { owner: string, balance: number, history: { number } }
type Account = typeof(setmetatable({} :: Fields, Account))

function Account.new(owner: string, balance: number): Account
    local fields: Fields = {
        owner = owner, balance = balance, history = { balance },
    }
    return setmetatable(fields, Account)
end

-- With `self: Account`, the checker checks each field that a method
-- reads or writes.
function Account.deposit(self: Account, amount: number)
    self.balance += amount
    table.insert(self.history, self.balance)
end

-- A method can report a failure with a second result: the reason.
function Account.withdraw(
    self: Account,
    amount: number
): (boolean, string?)
    if amount > self.balance then
        return false, `{self.owner} has only {self.balance}`
    end
    self.balance -= amount
    table.insert(self.history, self.balance)
    return true, nil
end

-- Draws a bar for each balance that the account has had.
function Account.draw(self: Account, y: number, color: string)
    canvas.text(40, y - 16, self.owner, "#8a93a5", 14)
    for i, balance in self.history do
        local x = 50 + 70 * i
        canvas.rect(x, y - balance * 0.8, 56, balance * 0.8, color)
        canvas.text(x + 4, y + 6, tostring(balance), color, 12)
    end
end

local alice = Account.new("alice", 100)
local bob = Account.new("bob", 20)

-- `:` passes the instance as `self`.
alice:deposit(50)
print(bob:withdraw(75))
print(alice:withdraw(75))
canvas.clear("#0c0e14")
alice:draw(200, "#82aaff")
bob:draw(320, "#f7a85b")
return alice.balance
