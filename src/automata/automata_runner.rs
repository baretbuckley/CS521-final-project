use super::Automata;


// Basic use case for the automata trait. limitations are that it expects deterministic automata
// and that the input is not dependant on the input
pub fn run_automata<C: Eq, O: Eq>(automata: &impl Automata<C, O>, string: impl Iterator<Item=C>) -> O {
    let mut state = automata.start_state();
    for c in string {
        for transition in automata.get_transitions(state) {
            if transition.0 == c {
                state = transition.2.into_iter().next().unwrap();
            }
        }
    }

    //automata.state_output(state, automata.get_transitions(state).next().unwrap().0)
    todo!("fix output getting to use get transitions")
}


mod tests {
    use crate::automata::{BasicAutomata, automata_runner::run_automata};

    #[test]
    pub fn parity_checker() {
        
        let mut odd_parity_aut: BasicAutomata<2> = BasicAutomata::new();
        let s_even = odd_parity_aut.add_state(false);
        let s_odd = odd_parity_aut.add_state(true);

        odd_parity_aut.set_transitions(s_even, &[s_even, s_odd]);
        odd_parity_aut.set_transitions(s_odd, &[s_odd, s_even]);

        assert!(run_automata(&odd_parity_aut, [0,1,1,0,0].into_iter()) == false);

        assert!(run_automata(&odd_parity_aut, [0,1,1,1,0].into_iter()) == true);

        assert!(run_automata(&odd_parity_aut, [].into_iter()) == false);
        assert!(run_automata(&odd_parity_aut, [1].into_iter()) == true);

        assert!(run_automata(&odd_parity_aut, [1, 1, 1, 1, 1, 0].into_iter()) == true);


    }
}

