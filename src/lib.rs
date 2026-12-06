use low_luajit::{AmountReturned, LuaState, reg};

mod automata;
mod ast;

extern "C-unwind" fn create_module(lua: LuaState) -> AmountReturned {
    println!("[rust] created a new module");

	lua.return_number(1.0)
}

extern "C-unwind" fn register_arg(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an argument into rust");

	lua.return_nil()
}

extern "C-unwind" fn register_assign(lua: LuaState) -> AmountReturned {
    println!("[rust] registered an assignment into rust");

	lua.return_nil()
}

extern "C-unwind" fn verify_module(lua: LuaState) -> AmountReturned {
    let number = lua.check_integer(1);

    println!("[rust] verifying module {}", number);

	lua.return_nil()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn luaopen_verylog(lua: LuaState) -> AmountReturned {
	println!("Hello from Rust!");

    lua.return_module(reg![create_module, register_arg, register_assign, verify_module])
}