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

struct Unit {
    decl: FunctionDecl,
    state: Vec<(Ident,Type)>,
    statements: Vec<Statement>,
    desc: Vec<StateDesc>
}

fn check_unit(lua: &LuaState) -> &Unit {
	unsafe { lua.check_full_userdata::<Unit>(1, UNIT_TYPE_NAME) }
}

fn check_unit_mut(lua: &mut LuaState) -> &mut Unit {
	unsafe { lua.check_full_userdata::<Unit>(1, UNIT_TYPE_NAME) }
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

fn check_expr(lua: &LuaState) -> &Expr<Term> {
	unsafe { lua.check_full_userdata::<Expr<Term>>(1, EXPR_TYPE_NAME) }
}

extern "C-unwind" fn create_expr_binary(mut lua: LuaState) -> AmountReturned {
    let lhs = check_expr(&lua);
    let op = lua.check_string(2);
    let rhs = check_expr(&lua);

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

extern "C-unwind" fn register_assign(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

	lua.return_nil()
}

extern "C-unwind" fn create_expr(mut lua: LuaState) -> AmountReturned {
    let s = lua.check_string(1);

    let comp_op = match s {
        "LT"  => CompareOp::LT,
        "LTE" => CompareOp::LTE,
        "GT"  => CompareOp::GT,
        "GTE" => CompareOp::GTE,
        "EQ"  => CompareOp::EQ,
        "NEQ" => CompareOp::NEQ,
        _ => CompareOp::EQ // fixme
    };

    let bin_op = match s {
        "Add" => BinaryOp::Add,
        "Sub" => BinaryOp::Sub,
        "BitAnd" => BinaryOp::BitAnd,
        "BitOr" => BinaryOp::BitOr,
        "BitXor" => BinaryOp::BitXor,
        _ => BinaryOp::Add // fixme
    };

    //CmpExpr
    //Expr

    lua.return_nil()
}

extern "C-unwind" fn register_transition(mut lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

    let unit = check_unit_mut(&mut lua);

//    StateDesc {
//        name: Ident,
//        return_expr: Expr<Term>,
//        transition: StateExpr
//    }

	lua.return_nil()
}

extern "C-unwind" fn verify_unit(mut lua: LuaState) -> AmountReturned {
    let unit = check_unit_mut(&mut lua);
    println!("[rust] verifying unit {}", unit.decl.name.name);

    let elem = Element::StatefulFunction(
        unit.decl.clone(),
        unit.state.clone(),
        unit.statements.clone(),
        unit.desc.clone());

	lua.return_none()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn luaopen_verylog(lua: LuaState) -> AmountReturned {
    lua.return_module(reg![
        declare_unit,
        create_type_reg,
        create_type_wire,
        create_expr_literal,
        create_expr_constant,
        create_expr_ident,
        create_expr_binary,
        register_transition,
        register_assign,
        verify_unit
    ])
}
