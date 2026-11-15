--!strict
-- A class in Luau is a table of methods, set as the `__index` field of
-- the metatable of each instance. `self` has the type of an instance.

local Account = {}
Account.__index = Account

type Fields = { owner: string, balance: number }
type Account = typeof(setmetatable({} :: Fields, Account))

function Account.new(owner: string, balance: number): Account
    return setmetatable({ owner = owner, balance = balance }, Account)
end

-- With `self: Account`, the checker checks each field that a method
-- reads or writes.
function Account.deposit(self: Account, amount: number)
    self.balance += amount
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
    return true, nil
end

function Account.__tostring(self: Account): string
    return `{self.owner}: {self.balance}`
end

local alice = Account.new("alice", 100)
local bob = Account.new("bob", 20)

-- `:` passes the instance as `self`.
alice:deposit(50)
print(bob:withdraw(75))
print(alice:withdraw(75))
print(tostring(alice), tostring(bob))
return alice.balance
