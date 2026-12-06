use std::{collections::HashMap, todo, unreachable};

use bitvec::prelude as bv;
use low_luajit::PCallError;

use super::super::super::ast::*;

enum State {
    Wire(u32), // state[idx]
    Bus(u32,u32), // state[from..to]
}

enum VarAssign {
    State(State),
    Local(State),
}

enum VarRef<'a> {
    State(State),
    Local(u32),
    Param(State),
    LitWire(bool),
    LitBus(&'a bv::BitSlice)
}

pub struct Function<'a> {
    params: Vec<usize>, // manually holding as vec to allow iteration
    state_size: usize,
    temp_size: usize,
    literal_size: usize,
    // state: bv::BitVec,
    // temp: bv::BitVec,
    // next_state: bv::BitVec,
    // literals: bv::BitVec,


    assignments: Vec<(VarAssign, Expr<VarRef<'a>>, bool)>, // (VarAssign |-> Expr, evaluated?)
    return_expr: Expr<VarRef<'a>>,
}

impl<'a> Function<'a> {

    fn make_state(var_type: &Type, state_size: &mut u32) -> State {
        match var_type {
            Type::Wire => {
                *state_size += 1;
                State::Wire(*state_size-1)
            },
            Type::Clock => {
                panic!("oh... we don't support clock types as variables yet...");
                unreachable!()
            },
            Type::Bus(from, to) => {
                let start: u32 = *state_size;
                *state_size += to-from;
                State::Bus(start, *state_size-1)
            },
        }
    }

    fn process_stmts(
        stmts: impl Iterator<Item=Statement>,
        ident_map: &HashMap<Ident, VarRef>,
        param_size: &mut u32,
        state_size: &mut u32,
        temp_size: &mut u32,
    ) -> () {
        let stmt = match stmts.next() {
            None => return,
            Some(s) => s,
        };
        match stmt {
            Statement::VarDecl(ident, var_type, expr) => {
                let var_state = Self::make_state(&var_type, &mut temp_size);
                let var_entry = ident_map.entry(ident);
                match var_entry {
                    std::collections::hash_map::Entry::Occupied(occupied_entry) => panic!("Woah, you trying to re initialize a variable on me? not on my watch"),
                    std::collections::hash_map::Entry::Vacant(vacant_entry) => todo!(),
                }
            },
            Statement::Assign(ident, expr) => todo!(),
            Statement::SeqAssign(ident, expr) => todo!(),
            Statement::IfStmt(cmp_expr, statements, statements1) => todo!(),
            Statement::Return(expr) => todo!(),
        }
    }

    pub fn new_from(fn_decl: FunctionDecl, state: Vec<(Ident,Type)>, stmts: Vec<Statement>) -> Self {
        let ident_map: HashMap<Ident,VarRef> = HashMap::new();
        let param_size: u32 = 0;
        let state_size: u32 = 0;
        let temp_size: u32 = 0;


        // Process params while also getting a count for amount of bits needed for it
        ident_map.extend(
            fn_decl.params.iter()
            .map(|(id, ty)|  {
                (id, VarRef::Param(Self::make_state(ty, &mut state_size)))
            })
        );
        // Handle state
        ident_map.extend(
            state.iter()
            .map(|(id, ty)|  {
                (id, VarRef::Param(Self::make_state(ty, &mut state_size)))
            })
        );
        
        for stmt in stmts {
            match stmt {
                Statement::VarDecl(ident, var_type, expr) => {
                    let var_state = Self::make_state(&var_type, &mut temp_size);

                },
                Statement::Assign(ident, expr) => todo!(),
                Statement::SeqAssign(ident, expr) => todo!(),
                Statement::IfStmt(cmp_expr, statements, statements1) => todo!(),
                Statement::Return(expr) => todo!(),
            }
        }

        todo!()
    }
}



