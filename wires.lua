-- #!/bin/luajit

package.cpath = "target/debug/?.dll;" .. package.cpath
package.cpath = "target/debug/lib?.so;" .. package.cpath

local verylog = require 'verylog'
local inspect = require 'inspect'

local src = io.open(arg[1], 'r'):read('*all'):gsub('//.-\n', '')
local err = s -> io.stderr:write(s)

local fmt, gsub, char = string.format, string.gsub, string.char

---- Parser ----
local function parse_err(ctx, s, i)
  local _, ln = gsub(s:sub(1, i), '\n', '')
  local esc = c -> char(27)..'['..c..'m'
  err('Syntax error. failed to match any parse rule\n')
  err(ln..' |\t'..esc('1;31')..s:sub(i+1, s:find('\n', i))..esc('0')..'\n')
  os.exit(1)
end

local function parse(ctx, s, i)
  if ctx==true then return true, i end
  if ctx==nil then parse_err(ctx, s, i) end
  local cur = {e=i}
  for p, tfn in pairs(ctx) do
    local b, e = s:find(p, i)
    if b and e > cur.e then cur = {b=b, p=p, e=e} end
  end
  if cur.e == i then return end
  return parse(ctx[cur.p](s:match(cur.p, i)), s, cur.e+1)
end

local function chunk(parser, src)
  local ok, i = true, 1
  repeat
    ok, i = parse(parser, src, i)
  until not ok
  return ok, i
end

local function recurse_chunk(ctx, s)
  if ctx==true then return true end
  if ctx==nil then parse_err(ctx, s, 1) end
  for i, info in pairs(ctx) do
    if s:find(info[1]) then
      return recurse_chunk(info[2](s:match(info[1])), s)
    end
  end
end

local clean = s -> s:match('%s*(.*)%s*')

---- verifier state ----
local units = {}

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
    typeinfo.node = verylog.create_type_wire()
    return true
  end,
    [mk('wire', '%[', GR.integer, '%]', '$')] = width -> do
    typeinfo.class = 'wire'
    local ok, w = pcall(tonumber, width)
    if not ok then error('invalid wire bundle width', width) end
    typeinfo.width = w
    typeinfo.node = verylog.create_type_reg(w)
    return true
  end,
  [mk('reg', '%[', GR.integer, '%]', '$')] = width -> do
    typeinfo.class = 'reg'
    local ok, w = pcall(tonumber, width)
    if not ok then error('invalid register size', width) end
    typeinfo.width = w
    typeinfo.node = verylog.create_type_reg(w)
    return true
  end,
}

local arguments_parser = args -> {
  [mk(GR.ident, ':', GR.glob)..','] = |name, tp| -> do
    local typeinfo = {}
    chunk(type_parser(typeinfo), tp)

    args[name] = typeinfo.node
    return true
  end,
}

function cmp_parser(expr, scope)
  local carry_com = |eval, op| -> |l, r| -> do
    local lexp, rexp = {}, {}
    recurse_chunk(expr_parser(lexp, scope), l)
    recurse_chunk(expr_parser(rexp, scope), r)

    if lexp.const and rexp.const then
      error('[constant cmp reduction] implement me :3')
    else
      expr.binop = op
      expr.lhs = lexp
      expr.rhs = rexp
      --print(inspect(expr),l,r)
      expr.node = verylog.create_cmpexpr_cmp(lexp.node, expr.binop, rexp.node)
    end

    return true
  end

  return {
    -- "("Cmp")"
    {mk(GR.args,'$'), cmp -> do
      expr.sub = {}
      recurse_chunk(cmp_parser(expr.sub, scope), cmp:sub(2,-2))
      --print(inspect(expr))

      expr.node = expr.sub.node
      return true
    end},
    -- LogicalOp = "&&" | "||" ;
    {mk(GR.glob, '&&', GR.blob), |lhs, rhs| -> do
      expr.lexp, expr.rexp = {}, {}
      recurse_chunk(cmp_parser(expr.lexp), l)
      recurse_chunk(cmp_parser(expr.rexp), r)

      expr.node = verylog.create_cmpexpr_and(expr.lexp.node, expr.rexp.node)

      return true
    end},
    {mk(GR.glob, '||', GR.blob), |lhs, rhs| -> do
      return true
    end},
    -- CmpOp = "<" | ">" | "<=" | ">=" | "==" | "!=" ;
    {mk(GR.glob, '<',  GR.blob), carry_com(|l, r| -> l < r, 'LT')},
    {mk(GR.glob, '<=', GR.blob), carry_com(|l, r| -> l <= r, 'LTE')},
    {mk(GR.glob, '>',  GR.blob), carry_com(|l, r| -> l > r, 'GT')},
    {mk(GR.glob, '>=', GR.blob), carry_com(|l, r| -> l >= r, 'GTE')},
    {mk(GR.glob, '==', GR.blob), carry_com(|l, r| -> l == r, 'EQ')},
    {mk(GR.glob, '!=', GR.blob), carry_com(|l, r| -> l ~= r, 'NEQ')},
    {mk('!', GR.blob), neg -> do
      return true
    end},
    -- "true" | "false" ;
    {mk('true','$'), || -> do
      term.v = true
      term.node = verylog.create_cmpexpr_true()

      return true
    end},
    {mk('false','$'), || -> do
      term.v = false
      term.node = verylog.create_cmpexpr_false()

      return true
    end},
  }
end

function expr_parser(expr, scope)
  local carry_int = |eval, op| -> |l, r| -> do
    local lexp, rexp = {}, {}
    recurse_chunk(expr_parser(lexp, scope), l)
    recurse_chunk(expr_parser(rexp, scope), r)

    if lexp.const and rexp.const then
      assert(lexp.v and rexp.v, 'Invalid binary expression')
      if lexp.w and rexp.w then
        assert(lexp.w == rexp.w, 'Bus width mismatch')
      end

      expr.v = eval(lexp.v, rexp.v)
      expr.w = lexp.w
      expr.const = true
      if expr.w then
        assert(lexp.tp and expr.v)
        expr.node = verylog.create_expr_literal(lexp.tp, expr.v)
      else
        assert(expr.v)
        expr.node = verylog.create_expr_constant(expr.v)
      end
    else
      expr.binop = op
      expr.lhs = lexp
      expr.rhs = rexp
      expr.node = verylog.create_expr_binary(lexp.node, expr.binop, rexp.node)
    end

    return true
  end
  print(mk(GR.glob, '%?', GR.glob, ':', GR.blob, '$'))

  return {
    -- Cmp "?" StateExpr ":" StateExpr
    [mk(GR.glob, '%?', GR.glob, ':', GR.blob, '$')] = |cmp, lhs, rhs| -> do
      unit.cmp, unit.lhs, unit.rhs = {}, {}, {}

      print('meowmeowmeow')
      recurse_chunk(cmp_parser(unit.cmp, state), cmp)
      chunk(expr_parser(unit.lhs, state), lhs)
      chunk(expr_parser(unit.rhs, state), rhs)

      assert(unit.cmp.node and unit.lhs.node and unit.rhs.node)
      unit.node = verylog.create_expr_ternary(unit.cmp.node, unit.lhs.node, unit.rhs.node)

      return true
    end,
    {mk(GR.glob, '%^', GR.blob), carry_int(|l, r| -> l ~ r, 'BitOr')},
    {mk(GR.glob, '&',  GR.blob), carry_int(|l, r| -> l & r, 'BitAnd')},
    {mk(GR.glob, '|',  GR.blob), carry_int(|l, r| -> l | r, 'BitXor')},
    {mk(GR.glob, '%+', GR.blob), carry_int(|l, r| -> l + r, 'Add')},
    {mk(GR.glob, '%-', GR.blob), carry_int(|l, r| -> l - r, 'Sub')},
    {mk(GR.integer, '\'b', GR.integer)..'%s*$', |width, val| -> do
      expr.v = tonumber(val)
      expr.w = tonumber(width)
      expr.const = true
      expr.tp = verylog.create_type_reg(expr.w)
      expr.node = verylog.create_expr_literal(expr.tp, expr.v)
      return true
    end},
    {mk(GR.integer, '\'d', GR.integer)..'%s*$', |width, val| -> do
      expr.v = tonumber(val, 2)
      expr.w = tonumber(width)
      expr.const = true
      expr.tp = verylog.create_type_reg(expr.w)
      expr.node = verylog.create_expr_literal(expr.tp, expr.v)
      return true
    end},
    {mk(GR.integer)..'%s*$', val -> do
      expr.v = tonumber(val)
      expr.const = true
      expr.node = verylog.create_expr_constant(expr.v)
      return true
    end},
    {mk(GR.ident)..'%s*$', ident -> do
      --assert(scope[ident], 'Unknown identifier: '..ident)
      expr.ref = ident
      expr.node = verylog.create_expr_ident(expr.ref)
      return true
    end},
  }
end

local initialization_parser = init -> {
  [mk(GR.ident, ':', GR.glob)..','] = |name, expr| -> do
    local constexpr = {}
    recurse_chunk(expr_parser(constexpr), expr)

    init[name] = constexpr
    return true
  end,
}

local comberr = 'cannot combinatorially assign to the same location more than once'

-- Statement
implementation_parser = |unit, scope| -> {
  -- "let" id ":" Type "=" Expr
  [mk('let', GR.ident, ':', GR.glob, '=', GR.glob, ';')] = |id, tp, exp| -> do
    assert(not scope.comb_assignments[id], comberr)

    local vartp = {}
    chunk(type_parser(vartp), tp)

    local assign_exp = {}
    recurse_chunk(expr_parser(assign_exp, unit.args), exp)
    scope.comb_assignments[id] = assign_exp

    table.insert(scope.stmts,
      verylog.create_statement_vardecl(id, vartp.node, assign_exp.node)
    )

    return true
  end,
  -- id "=" Expr (combinatorial assignment)
  [mk(GR.ident, '=', GR.glob, ';')] = |id, exp| -> do
    err("making assign")
    err(id, exp)
    -- assert(not scope.comb_assignments[id], comberr)

    local assign_exp = {}
    recurse_chunk(expr_parser(assign_exp, unit.args), exp)
    scope.comb_assignments[id] = assign_exp

    table.insert(scope.stmts,
      verylog.create_statement_assign(id, assign_exp.node)
    )

    return true
  end,
  -- id ":=" Expr (sequential assignment)
  [mk(GR.ident, ':=', GR.glob, ';')] = |id, exp| -> do
    print(exp)
    local assign_exp = {}
    recurse_chunk(expr_parser(assign_exp, unit.args), exp)
    scope.seq_assignments[id] = assign_exp

    table.insert(scope.stmts,
      verylog.create_statement_seqassign(id, assign_exp.node)
    )

    return true
  end,
  -- "if" Cmp "{" {Statement ";"} "}"
  [mk('if', GR.glob, GR.body)] = |cmp, body| -> do
    local pred = {}
    recurse_chunk(cmp_parser(pred, unit.args), cmp)
    
    local ifscope = { seq_assignments = {}, comb_assignments = {}, stmts = {} }
    chunk(implementation_parser(unit, ifscope), body:sub(2,-2))

    table.insert(scope.stmts,
      verylog.create_statement_if(pred.node, ifscope.stmts)
    )

    return true
  end,
  -- "if" Cmp "{" {Statement ";"} "}" "else" "{" {Statement ";"} "}"
  [mk('if', GR.glob, GR.body, 'else', GR.body)] = |cmp, body_t, body_f| -> do
    local pred = {}
    recurse_chunk(cmp_parser(pred, unit.args), cmp)

    local ifscope = { seq_assignments = {}, comb_assignments = {}, stmts = {} }
    chunk(implementation_parser(unit, ifscope), body_t:sub(2,-2))
    local elsescope = { seq_assignments = {}, comb_assignments = {}, stmts = {} }
    chunk(implementation_parser(unit, elsescope), body_f:sub(2,-2))

    table.insert(scope.stmts,
      verylog.create_statement_if(pred.node, ifscope.stmts, elsescope.stmts)
    )

    return true
  end,
  -- "return" Expr
  [mk('return', GR.glob, ';')] = ret -> do
    local ret_exp = {}
    recurse_chunk(expr_parser(ret_exp, unit.args), ret)

    table.insert(scope.stmts, verylog.create_statement_return(ret_exp.node))
    
    return true
  end
}

local function state_expr_parser(unit, state)
  return {
    -- Cmp "?" StateExpr ":" StateExpr
    [mk(GR.glob, '%?', GR.glob, ':', GR.blob, '$')] = |cmp, lhs, rhs| -> do
      unit.cmp, unit.lhs, unit.rhs = {}, {}, {}

      recurse_chunk(cmp_parser(unit.cmp, state), cmp)
      chunk(state_expr_parser(unit.lhs, state), lhs)
      chunk(state_expr_parser(unit.rhs, state), rhs)

      assert(unit.cmp.node and unit.lhs.node and unit.rhs.node)
      unit.node = verylog.create_stateexpr_ternary(unit.cmp.node, unit.lhs.node, unit.rhs.node)

      return true
    end,
    -- StateExpr "|" StateExpr  (optional)
    [mk(GR.glob, '|', GR.blob, '$')] = |lhs, rhs| -> do
      unit.lhs, unit.rhs = {}, {}

      chunk(state_expr_parser(unit.lhs, state), lhs)
      chunk(state_expr_parser(unit.rhs, state), rhs)

      unit.node = verylog.create_stateexpr_optional(unit.lhs.node, unit.rhs.node)
      return true
    end,
    -- "Any" | id   (any or id)
    [mk(GR.ident, '$')] = ident -> do
      if ident == 'Any' then
        unit.any = true
        unit.node = verylog.create_stateexpr_any()
      else
        unit.ref = ident
        unit.node = verylog.create_stateexpr_ident(unit.ref)
      end

      return true
    end,
  }
end

local state_desc_parser = unit -> {
  -- id ":" Expr "=>" StateExpr ;
  [mk(GR.ident, ':', GR.glob, '=>', GR.glob, ';')] = |id, expr, state_expr| -> do
    if unit.desc[id] then error('duplicate state '..id) end
    local tfns = {}

    tfns.expr, tfns.state_expr = {}, {} -- (input -> Expr), (input -> StateExpr)
    recurse_chunk(expr_parser(tfns.expr, unit.args), expr) -- must be same type as return type
    chunk(state_expr_parser(tfns.state_expr, unit.args), state_expr)

    assert(tfns.expr.node and tfns.state_expr.node)
    
    verylog.register_transition(unit.verifier, id, tfns.expr.node, tfns.state_expr.node)

    unit.desc[id] = tfns
    return true
  end
}

local declaration_parser = {
  [GR.ident] = keyword -> ({
    declare = { [mk(GR.ident, GR.args, '->', GR.glob, 'with', GR.args, ';')] =
    |name, params, ret, with| -> do
      local args, rettp, state = {}, {}, {}
      chunk(arguments_parser(args), params:sub(2,-2)..',')
      chunk(arguments_parser(state), with:sub(2,-2)..',')
      chunk(type_parser(rettp), ret)

      local verifier = verylog.declare_unit(name, args, state, rettp.node)
      units[name] = { args=args, rettp=rettp, state=state, verifier=verifier }

      return true
    end },
    implement = { [mk(GR.ident, GR.body)] = |name, body| -> do
      assert(units[name], fmt('unit `%s` must be declared before being implemented', name))

      local scope = { seq_assignments = {}, comb_assignments = {}, stmts = {} }
      units[name].scope = scope

      chunk(implementation_parser(units[name], scope), body:sub(2,-2))

      verylog.register_impl(units[name].verifier, scope.stmts)

      return true
    end },
    describe = { [mk(GR.ident, 'with', GR.args, GR.body)] =
    |name, init_state, body| -> do -- stateful
      assert(units[name], fmt('unit `%s` must be declared before being defined', name))

      local init = {}
      chunk(initialization_parser(init), init_state:sub(2,-2)..',')

      units[name].desc = { transitions = {}, initial_state = init }
      chunk(state_desc_parser(units[name]), body:sub(2,-2))

      return true
    end, [mk(GR.ident, GR.body)] = |name, body| -> do -- stateless
      assert(units[name], fmt('unit `%s` must be declared before being defined', name))

      units[name].desc = { transitions = {} }
      chunk(state_desc_parser(units[name]), body:sub(2,-2))

      return true
    end },
  })[keyword]
}

chunk(declaration_parser, src)

-- Then verify all units
for nm, unit in pairs(units) do
  verylog.verify_unit(unit.verifier)
end
