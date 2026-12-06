#![allow(unused)]
use low_luajit::{AmountReturned, LuaState, reg};
use crate::ast::*;
use std::ffi::CStr;

//mod automata;
mod ast;
mod bitvec;

const UNIT_TYPE_NAME: &CStr =  c"VerylogUnit";
const TYPE_TYPE_NAME: &CStr =  c"VerylogType";
const EXPR_TYPE_NAME: &CStr =  c"VerylogExpr";
const STATEEXPR_TYPE_NAME: &CStr =  c"VerylogStateExpr";
const CMPEXPR_TYPE_NAME: &CStr =  c"VerylogCmpExpr";
const CMPTERM_TYPE_NAME: &CStr =  c"VerylogCmpTerm";

struct Unit {
    decl: FunctionDecl,
    state: Vec<(Ident,Type)>,
    statements: Vec<Statement>,
    desc: Vec<StateDesc>
}

fn check_unit(lua: &LuaState, i: i32) -> &Unit {
	unsafe { lua.check_full_userdata::<Unit>(i, UNIT_TYPE_NAME) }
}

fn check_unit_mut(lua: &mut LuaState, i: i32) -> &mut Unit {
	unsafe { lua.check_full_userdata::<Unit>(i, UNIT_TYPE_NAME) }
}

extern "C-unwind" fn declare_unit(mut lua: LuaState) -> AmountReturned {
    let mut params: Vec<(Ident, Type)> = Vec::new();
    let name = Ident::new(lua.check_string(1));

    let idx = 2;
    lua.push_nil();
    while lua.next(idx) {
        params.push((Ident::new(lua.check_string(-2)), Type::Wire));
        lua.pop(1);
    }

    let mut unit = Unit{
        decl: FunctionDecl { name: name, params: params, ret_type: Type::Wire },
        state: Vec::new(),
        statements: Vec::new(),
        desc: Vec::new()
    };

    lua.new_full_userdata::<Unit>(unit);

	if lua.new_userdata_metatable(UNIT_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Unit>(); }
	}
	lua.set_metatable(-2);

    println!("[rust] declared a new unit");

	lua.return_any(1)
}

extern "C-unwind" fn create_type_reg(mut lua: LuaState) -> AmountReturned {
    let width = lua.check_integer(1);

    lua.new_full_userdata::<Type>(Type::Bus(width as u32-1, 0));

	if lua.new_userdata_metatable(TYPE_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Type>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_type_wire(mut lua: LuaState) -> AmountReturned {
    lua.new_full_userdata::<Type>(Type::Wire);

	if lua.new_userdata_metatable(TYPE_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Type>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

fn check_type(lua: &LuaState) -> &Type {
	unsafe { lua.check_full_userdata::<Type>(1, TYPE_TYPE_NAME) }
}

extern "C-unwind" fn create_expr_literal(mut lua: LuaState) -> AmountReturned {
    let tp = check_type(&lua);
    let v = lua.check_integer(2);
    let exp = Expr::<Term>::Term(ast::Term::Literal(Literal{tp: tp.clone(), v: v as u32}));

    lua.new_full_userdata::<Expr<Term>>(exp);

	if lua.new_userdata_metatable(EXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Expr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

fn check_expr(lua: &LuaState, i: i32) -> &Expr<Term> {
	unsafe { lua.check_full_userdata::<Expr<Term>>(i, EXPR_TYPE_NAME) }
}

extern "C-unwind" fn create_expr_binary(mut lua: LuaState) -> AmountReturned {
    let lhs = check_expr(&lua, 1);
    let op = lua.check_string(2);
    let rhs = check_expr(&lua, 2);

    let bin_op = match op {
        "Add" => BinaryOp::Add,
        "Sub" => BinaryOp::Sub,
        "BitAnd" => BinaryOp::BitAnd,
        "BitOr" => BinaryOp::BitOr,
        "BitXor" => BinaryOp::BitXor,
        _ => BinaryOp::Add // fixme
    };

    let exp = Expr::<Term>::Binary(Box::new(lhs.clone()), bin_op, Box::new(rhs.clone()));

    lua.new_full_userdata::<Expr<Term>>(exp);

	if lua.new_userdata_metatable(EXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Expr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_expr_constant(mut lua: LuaState) -> AmountReturned {
    let v = lua.check_integer(1);
    let exp = Expr::<Term>::Term(ast::Term::Literal(Literal{tp: Type::Constant, v: v as u32}));

    lua.new_full_userdata::<Expr<Term>>(exp);

	if lua.new_userdata_metatable(EXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Expr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_expr_ident(mut lua: LuaState) -> AmountReturned {
    let name = Ident::new(lua.check_string(1));
    let exp = Expr::<Term>::Term(ast::Term::Ident(name));

    lua.new_full_userdata::<Expr<Term>>(exp);

	if lua.new_userdata_metatable(EXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<Expr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

fn check_stateexpr(lua: &LuaState, i: i32) -> &StateExpr {
	unsafe { lua.check_full_userdata::<StateExpr>(i, STATEEXPR_TYPE_NAME) }
}

extern "C-unwind" fn create_stateexpr_ident(mut lua: LuaState) -> AmountReturned {
    let exp = StateExpr::State(Ident::new(lua.check_string(1)));

    lua.new_full_userdata::<StateExpr>(exp);

	if lua.new_userdata_metatable(STATEEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<StateExpr>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_stateexpr_any(mut lua: LuaState) -> AmountReturned {
    let exp = StateExpr::Any;

    lua.new_full_userdata::<StateExpr>(exp);

	if lua.new_userdata_metatable(STATEEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<StateExpr>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_stateexpr_optional(mut lua: LuaState) -> AmountReturned {
    let lhs = check_stateexpr(&lua, 1);
    let rhs = check_stateexpr(&lua, 2);

    let exp = StateExpr::Optional(Box::new(lhs.clone()), Box::new(rhs.clone()));

    lua.new_full_userdata::<StateExpr>(exp);

	if lua.new_userdata_metatable(STATEEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<StateExpr>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

fn check_cmpterm(lua: &LuaState, i: i32) -> &CmpTerm<Term> {
	unsafe { lua.check_full_userdata::<CmpTerm<Term>>(i, CMPTERM_TYPE_NAME) }
}

fn check_cmpexpr(lua: &LuaState, i: i32) -> &CmpExpr<Term> {
	unsafe { lua.check_full_userdata::<CmpExpr<Term>>(i, CMPEXPR_TYPE_NAME) }
}

extern "C-unwind" fn create_cmpterm_true(mut lua: LuaState) -> AmountReturned {
    let exp = CmpTerm::<Term>::True;

    lua.new_full_userdata::<CmpTerm<Term>>(exp);

	if lua.new_userdata_metatable(CMPTERM_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpTerm<Term>>(); }
	}
	lua.set_metatable(-2);
        
	lua.return_any(1)
}

extern "C-unwind" fn create_cmpterm_false(mut lua: LuaState) -> AmountReturned {
    let exp = CmpTerm::<Term>::False;

    lua.new_full_userdata::<CmpTerm<Term>>(exp);

	if lua.new_userdata_metatable(CMPTERM_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpTerm<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_cmpterm_group(mut lua: LuaState) -> AmountReturned {
    let expr = check_cmpexpr(&lua, 1);

    lua.new_full_userdata::<CmpTerm<Term>>(CmpTerm::<Term>::Group(Box::new(expr.clone())));

	if lua.new_userdata_metatable(CMPTERM_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpTerm<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_cmpexpr_cmp(mut lua: LuaState) -> AmountReturned {
    let lhs = check_expr(&lua, 1);
    let op = lua.check_string(2);
    let rhs = check_expr(&lua, 2);

    let comp_op = match op {
        "LT"  => CompareOp::LT,
        "LTE" => CompareOp::LTE,
        "GT"  => CompareOp::GT,
        "GTE" => CompareOp::GTE,
        "EQ"  => CompareOp::EQ,
        "NEQ" => CompareOp::NEQ,
        _ => CompareOp::EQ // fixme
    };

    let exp = CmpExpr::<Term>::CmpOp(lhs.clone(), comp_op, rhs.clone());

    lua.new_full_userdata::<CmpExpr<Term>>(exp);

	if lua.new_userdata_metatable(CMPEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpExpr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_cmpexpr_and(mut lua: LuaState) -> AmountReturned {
    let term = check_cmpterm(&lua, 1);
    let expr = check_cmpexpr(&lua, 2);

    lua.new_full_userdata::<CmpExpr<Term>>(CmpExpr::<Term>::And(term.clone(), Box::new(expr.clone())));

	if lua.new_userdata_metatable(CMPEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpExpr<Term>>(); }
	}
	lua.set_metatable(-2);
    
	lua.return_any(1)
}

extern "C-unwind" fn create_cmpexpr_or(mut lua: LuaState) -> AmountReturned {
    let term = check_cmpterm(&lua, 1);
    let expr = check_cmpexpr(&lua, 2);

    lua.new_full_userdata::<CmpExpr<Term>>(CmpExpr::<Term>::Or(term.clone(), Box::new(expr.clone())));

	if lua.new_userdata_metatable(CMPEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpExpr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_cmpexpr_not(mut lua: LuaState) -> AmountReturned {
    let term = check_cmpterm(&lua, 1);

    lua.new_full_userdata::<CmpExpr<Term>>(CmpExpr::<Term>::Not(term.clone()));

	if lua.new_userdata_metatable(CMPEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpExpr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_cmpexpr_term(mut lua: LuaState) -> AmountReturned {
    let term = check_cmpterm(&lua, 1);

    lua.new_full_userdata::<CmpExpr<Term>>(CmpExpr::<Term>::Term(term.clone()));

	if lua.new_userdata_metatable(CMPEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<CmpExpr<Term>>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}

extern "C-unwind" fn create_stateexpr_ternary(mut lua: LuaState) -> AmountReturned {
    let cmp = check_cmpexpr(&lua, 1);
    let lhs = check_stateexpr(&lua, 2);
    let rhs = check_stateexpr(&lua, 3);

    let exp = StateExpr::Ternary(cmp.clone(), Box::new(lhs.clone()), Box::new(rhs.clone()));

    lua.new_full_userdata::<StateExpr>(exp);

	if lua.new_userdata_metatable(STATEEXPR_TYPE_NAME) {
		unsafe { lua.set_drop_gc_metamethod::<StateExpr>(); }
	}
	lua.set_metatable(-2);

	lua.return_any(1)
}


extern "C-unwind" fn register_assign(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

	lua.return_nil()
}

extern "C-unwind" fn register_transition(mut lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

    let unit = check_unit_mut(&mut lua, 1);

//    StateDesc {
//        name: Ident,
//        return_expr: Expr<Term>,
//        transition: StateExpr
//    }

	lua.return_nil()
}

extern "C-unwind" fn verify_unit(mut lua: LuaState) -> AmountReturned {
    let unit = check_unit_mut(&mut lua, 1);
    println!("[rust] verifying unit {}", unit.decl.name.name);

    let elem = Element::StatefulFunction(
        unit.decl.clone(),
        unit.state.clone(),
        unit.statements.clone(),
        unit.desc.clone());

    println!("[rust] okay rust nerds, here is the ast element which will eventually have everything u need. knock yourself out c:");

	lua.return_none()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn luaopen_verylog(lua: LuaState) -> AmountReturned {
    // This defines the API to the verifier
    lua.return_module(reg![
        declare_unit,
        verify_unit,
        // types
        create_type_reg,
        create_type_wire,
        // cmp expressions
        create_cmpterm_true,
        create_cmpterm_false,
        create_cmpterm_group,
        create_cmpexpr_cmp,
        create_cmpexpr_and,
        create_cmpexpr_or,
        create_cmpexpr_not,
        create_cmpexpr_term,
        // binary expressions
        create_expr_literal,
        create_expr_constant,
        create_expr_ident,
        create_expr_binary,
        // state expressions
        create_stateexpr_ident,
        create_stateexpr_optional,
        create_stateexpr_ternary,
        create_stateexpr_any,
        register_transition,
        // implementation
        register_assign
    ])
}
