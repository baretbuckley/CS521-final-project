use low_luajit::{AmountReturned, LuaState, reg};

mod automata;
mod ast;

extern "C-unwind" fn register_arg(lua: LuaState) -> AmountReturned {
    println!("registered an argument into rust");

	lua.return_nil()
}

extern "C-unwind" fn register_assign(lua: LuaState) -> AmountReturned {
    println!("registered an assignment into rust");

	lua.return_nil()
}

#[unsafe(no_mangle)]
extern "C-unwind" fn luaopen_verylog(lua: LuaState) -> AmountReturned {
	println!("Hello from Rust!");

	lua.return_module(reg![register_arg, register_assign])
}

//fn main() {
//    println!("Hello, world!");
//}
