use low_luajit::{AmountReturned, LuaState, reg};
use crate::ast::Unit;
use std::ffi::CStr;

mod automata;
mod ast;

const UNIT_TYPE_NAME: &CStr =  c"VerylogUnit";

fn check_unit(lua: &LuaState) -> &Unit {
	unsafe { lua.check_full_userdata::<Unit>(1, UNIT_TYPE_NAME) }
}

fn check_unit_mut(lua: &mut LuaState) -> &mut Unit {
	unsafe { lua.check_full_userdata::<Unit>(1, UNIT_TYPE_NAME) }
}

extern "C-unwind" fn create_unit(mut lua: LuaState) -> AmountReturned {
    let mut vmod = Unit {
        name: String::from(lua.check_string(1)),
        elem: Element{
            
        }
    };

    lua.new_full_userdata::<Unit>(vmod);

//	if lua.new_userdata_metatable(NUM_VECTOR_TYPE_NAME) {
//		unsafe { lua.set_drop_gc_metamethod::<Unit>(); }
//		lua.push_cfunction(to_string);
//		lua.set_field(-2, c"__tostring");
//	}
//	lua.set_metatable(-2);

    println!("[rust] created a new unit");

	lua.return_any(1)
}

extern "C-unwind" fn register_arg(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an argument into rust");

	lua.return_nil()
}

extern "C-unwind" fn register_assign(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

	lua.return_nil()
}

extern "C-unwind" fn verify_unit(lua: LuaState) -> AmountReturned {
    let number = lua.check_integer(1);

    println!("[rust] verifying unit {}", number);

	lua.return_nil()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn luaopen_verylog(lua: LuaState) -> AmountReturned {
	println!("Hello from Rust!");

    lua.return_module(reg![create_unit, register_arg, register_assign, verify_unit])
}