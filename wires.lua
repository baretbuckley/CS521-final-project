#!/bin/luajit

package.cpath = "target/debug/lib?.so;" .. package.cpath

local verylog = require('verylog')

local ffi = require 'ffi'
local src = io.open(arg[1], 'r'):read('*all'):gsub('//.-\n', '')
local err = s -> io.stderr:write(s)

local fmt, gsub, char = string.format, string.gsub, string.char

---- Parser ----
local function parse_err(ctx, s, i)
  local _, ln = gsub(s:sub(1,i), '\n', '')
  local esc = c -> char(27)..'['..c..'m'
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
  blob      = '(.*)',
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

local bool_binops = {
  { mk(GR.glob, '==', GR.glob) },
  { mk(GR.glob, '<',  GR.glob) },
  { mk(GR.glob, '<=', GR.glob) },
  { mk(GR.glob, '>=', GR.glob) },
  { mk(GR.glob, '>',  GR.glob) },
}

local function constexpr_parser(expr)
  local carry = eval -> |l, r| -> do
    local lexp, rexp = {}, {}
    chunk(constexpr_parser(lexp), l)
    chunk(constexpr_parser(rexp), r)
    assert(lexp.v and rexp.v, 'Invalid binary expression')

    print(lexp.v, rexp.v)
    print(eval(lexp.v, rexp.v))
    expr.v = eval(lexp.v, rexp.v)

    return true
  end

  return {
    [mk(GR.glob, '%+', GR.blob)] = carry(|l, r| -> l + r),
    [mk(GR.glob, '%-', GR.blob)] = carry(|l, r| -> l - r),
    [mk(GR.glob, '&',  GR.blob)] = carry(|l, r| -> l & r),
    [mk(GR.glob, '%^', GR.blob)] = carry(|l, r| -> l ~ r),
    [mk(GR.glob, '|',  GR.blob)] = carry(|l, r| -> l | r),
    [mk(GR.integer, '\'b', GR.integer)..'%s*$'] = |width, val| -> do
      expr.v = tonumber(val)
      expr.w = tonumber(width)
      return true
    end,
    [mk(GR.integer)..'%s*$'] = |val| -> do
      expr.v = tonumber(val)
      return true
    end,
  }
end

local initialization_parser = init -> {
  [mk(GR.ident, ':', GR.glob)..','] = |name, expr| -> do
    local constexpr = {}
    chunk(constexpr_parser(constexpr), expr)

    init[name] = constexpr
    return true
  end,
}

local implementation_parser = impl -> {
  [mk(GR.ident, ':=', GR.ident, ';')] = |lhs, rhs| -> do
    impl.assignments[lhs] = rhs
    print('\tassigning', lhs, 'to', rhs)
    return true
  end,
  [mk('return', GR.ident, ';')] = ret -> do
    impl.returns = ret
    print('\treturning from implementation with', ret)
    return true
  end
}

local state_desc_parser = desc -> {
  [mk(GR.ident, ':', GR.glob, '=>', GR.glob, ';')] = |id, arg, to| -> do
    print('\tasserting that', id, 'when invoked with', arg, 'transitions to state', to)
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
    describe = { [mk(GR.ident, 'with', GR.args, GR.body)] = |name, init_state, body| -> do -- stateful
      assert(modules[name], fmt('module `%s` must be declared before being defined', name))
      print('[description]', name)

      local init = {}
      chunk(initialization_parser(init), init_state:sub(2,-2)..',')

      modules[name].desc = { transitions = {}, initial_state = init }
      chunk(state_desc_parser(modules[name].desc), body:sub(2,-2))

      return true
    end, [mk(GR.ident, GR.body)] = |name, body| -> do -- stateless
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

  local checker = verylog.create_module()

  for arg, tp in pairs(mod.args) do
    verylog.register_arg(checker, 123)
  end

  for iarg, tp in pairs(mod.state) do
  end

  if mod.impl then
    for to, from in pairs(mod.impl.assignments) do
      verylog.register_assign(checker, 123)
    end
  end

  verylog.verify_module(checker)
end