use step03_enums::*;

const EXAMPLE: &str = "dup\nmul\nhalt\n\npop\nadd\nhalt\n\njmp 0\n\npush 5\nsub\nhalt\n";

fn run_text(text: &str, start: i64) -> Outcome {
    run(&parse_program(text).unwrap(), start)
}

#[test]
fn parses_instructions() {
    assert_eq!(parse_instr("push -3"), Some(Instr::Push(-3)));
    assert_eq!(parse_instr("jz 12"), Some(Instr::Jz(12)));
    assert_eq!(parse_instr("over"), Some(Instr::Over));
}

#[test]
fn rejects_invalid_instructions() {
    for line in ["", "fly", "push", "push x", "jmp -1", "add 1"] {
        assert_eq!(parse_instr(line), None, "{line:?}");
    }
    assert_eq!(parse_program("dup\nfly\nhalt"), None);
}

#[test]
fn halts_with_top_of_stack() {
    assert_eq!(run_text("push 3\nsub\nhalt", 10), Outcome::Halted(7));
    assert_eq!(run_text("push 2\nswap\nhalt", 10), Outcome::Halted(10));
    assert_eq!(run_text("push 2\nover\nadd\nhalt", 10), Outcome::Halted(12));
}

#[test]
fn halts_at_program_end() {
    assert_eq!(run_text("dup\nadd", 4), Outcome::Halted(8));
    assert_eq!(run_text("pop", 4), Outcome::Underflow { pc: 1 });
}

#[test]
fn jumps_on_zero_only() {
    let text = "jz 3\npush 1\nhalt\npush 2\nhalt";
    assert_eq!(run_text(text, 0), Outcome::Halted(2));
    assert_eq!(run_text(text, 7), Outcome::Halted(1));
}

#[test]
fn reports_failures() {
    assert_eq!(
        run_text("pop\npush 1\nadd\nhalt", 0),
        Outcome::Underflow { pc: 2 }
    );
    assert_eq!(run_text("jmp 0", 0), Outcome::StepLimit);
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 105);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 1001);
}
