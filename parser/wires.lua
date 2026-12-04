#!/bin/luajit

local ffi = require 'ffi'
local src = io.open(arg[1], 'r'):read('*all'):gsub('//.-\n', '')
local err = s -> io.stderr:write(s)

local fmt = string.format
local gmatch = string.gmatch

---- Parser ----
local function parse_err(ctx, s, i)
  local _, ln = string.gsub(s:sub(1,i), '\n', '')
  local esc = c -> string.char(27)..'['..c..'m'
  err('Syntax error. failed to match any parse rule\n')
  err(ln..' |\t'..esc('1;31')..s:sub(i+1, s:find('\n', i))..esc('0')..'\n')
  os.exit(1)
end

local function parse(ctx, s, i)
  if ctx==true then return true, i end
  if ctx==nil then parse_err(ctx, s, i) end
  local ord = {}
  for p, tfn in pairs(ctx) do
    local b, e = s:find(p, i)
    if b then table.insert(ord, {b, p, e}) end
  end
  if #ord == 0 then return end
  table.sort(ord, |l, r| -> l[1] < r[1])
  local p = ord[1][2]
  local tfn = ctx[ord[1][2]]
  return parse(tfn(s:match(p, i)), s, ord[1][3]+1)
end

local function chunk(parser, src)
  local ok, i = true, 1
  repeat
    ok, i = parse(parser, src, i)
  until not ok
  return ok, i
end

local clean = s -> s:match('%s*(.*)%s*')

---- verifier state ----
local modules = {}

---- language grammar rules ----
local mk = |...| -> '^%s*'..table.concat({...}, '%s*')
local GR = {
  ident     = '([_%a][_%w]*)',
  args      = '(%b())',
  tosemi    = '(.-);',
  glob      = '(.-)',
  body      = '(%b{})',
  integer   = '(%d+)',
}

local type_parser = typeinfo -> {
  [mk('wire', '$')] = || -> do
    typeinfo.class = 'wire'
    return true
  end,
  [mk('reg', '%[', GR.integer, '%]', '$')] = width -> do
    typeinfo.class = 'reg'
    local ok, w = pcall(tonumber, width)
    if not ok then error('invalid register size', width) end
    typeinfo.width = w
    return true
  end,
}

local arguments_parser = args -> {
  [mk(GR.ident, ':', GR.glob)..','] = |name, tp| -> do
    local typeinfo = {}
    chunk(type_parser(typeinfo), tp)

    args[name] = typeinfo
    return true
  end,
}

local binops = {
  { mk(GR.glob, '==', GR.glob) },
  { mk(GR.glob, '<', GR.glob) },
  { mk(GR.glob, '<=', GR.glob) },
  { mk(GR.glob, '>=', GR.glob) },
  { mk(GR.glob, '>', GR.glob) },

  { mk(GR.glob, '%+', GR.glob) },
  { mk(GR.glob, '%-', GR.glob) },
  { mk(GR.glob, '&', GR.glob) },
  { mk(GR.glob, '%^', GR.glob) },
  { mk(GR.glob, '|', GR.glob) },
}

local implementation_parser = impl -> {
  [mk(GR.ident, ':=', GR.ident, ';')] = |lhs, rhs| -> do
    impl.assignments[lhs] = rhs
    print('assigning', lhs, 'to', rhs)
    return true
  end,
  [mk('return', GR.ident, ';')] = ret -> do
    impl.returns = ret
    print('returning from implementation with', ret)
    return true
  end
}

local state_desc_parser = desc -> {
  [mk(GR.ident, ':', GR.glob, '=>', GR.glob, ';')] = |id, arg, to| -> do
    --desc[]
    print('asserting that', id, 'when invoked with', arg, 'transitions to state', to)
    return true
  end
}

local declaration_parser = {
  [GR.ident] = keyword -> ({
    declare = { [mk(GR.ident, GR.args, '->', GR.glob, 'with', GR.args, ';')] = |name, params, ret, state| -> do
      print('[declared]', name, params, ret)

      local args, rettp, state = {}, {}, {}
      chunk(arguments_parser(args), params:sub(2,-2)..',')
      chunk(type_parser(rettp), ret)

      modules[name] = { args=args, rettp=rettp, state=state }
      return true
    end },
    implement = { [mk(GR.ident, GR.body)] = |name, body| -> do
      assert(modules[name], fmt('module `%s` must be declared before being implemented', name))
      print('[implementation]', name)

      modules[name].impl = { assignments = {} }
      chunk(implementation_parser(modules[name].impl), body:sub(2,-2))

      return true
    end },
    describe = { [mk(GR.ident, 'with', GR.args, GR.body)] = |name, init_state, body| -> do
      assert(modules[name], fmt('module `%s` must be declared before being defined', name))
      print('[description]', name)

      modules[name].desc = { transitions = {} }
      chunk(state_desc_parser(modules[name].desc), body:sub(2,-2))

      return true
    end, [mk(GR.ident, GR.body)] = |name, body| -> do
      assert(modules[name], fmt('module `%s` must be declared before being defined', name))
      print('[description]', name)

      modules[name].desc = { transitions = {} }
      chunk(state_desc_parser(modules[name].desc), body:sub(2,-2))

      return true
    end },
  })[keyword]
}

chunk(declaration_parser, src)

for nm, mod in pairs(modules) do
  print('=== module', nm)

  for arg, tp in pairs(mod.args) do
  end

  for iarg, tp in pairs(mod.state) do

  end

  for to, from in pairs(mod.impl.assignments) do
  end
end