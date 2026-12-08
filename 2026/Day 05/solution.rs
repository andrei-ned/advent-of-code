use std::fs;
use std::io::Error;
use std::collections::HashSet;

#[derive(Debug)]
#[derive(PartialEq)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32,i32),
    Octal,
    Backspace,
}

fn char_to_i32(b: u8) -> i32 {
    (b - b'0') as i32
}

fn extract_command(cmd: &str) -> Button {
    let command_bytes = cmd.as_bytes();
        match command_bytes[0] {
        b'*' => {
            Button::Multiply(char_to_i32(command_bytes[1]))
        },
        b'/' => {
            Button::Divide(char_to_i32(command_bytes[1]))
        },
        b'o' => {
            Button::Octal
        },
        b'b' => {
            Button::Backspace
        },
        _ => {
            if command_bytes.len() == 1 {
                return Button::Append(char_to_i32(command_bytes[0]));
            }
            Button::Replace(char_to_i32(command_bytes[0]), char_to_i32(command_bytes[3]))
        },
    }
}

fn press_button(value: i32, btn: &Button) -> i32 {
    match btn {
        Button::Append(x) => value * 10 + *x,
        Button::Divide(x) => value / *x,
        Button::Multiply(x) => value * *x,
        Button::Backspace => value / 10,
        Button::Replace(x,y) => {
            let mut d0 = value % 10;
            let mut d1 = (value / 10) % 10;
            let mut d2 = (value / 100) % 10;
            let mut d3 = (value / 1000) % 10;
            if d0 == *x {
                d0 = *y;
            }
            if d1 == *x {
                if d1 != 0 || d2 != 0 || d3 != 0 {
                    d1 = *y;
                }
            }
            if d2 == *x {
                if d2 !=0 || d3 != 0 {
                    d2 = *y;
                }
            }
            if d3 == *x && d3 != 0 { // this was added for part 2, shame on me for not making this more generic
                d3 = *y;
            }
            d3 * 1000 + d2 * 100 + d1 * 10 + d0
        },
        Button::Octal => {
            let oct_str = format!("{:o}", value);
            let dec = i32::from_str_radix(&oct_str, 10).unwrap();
            dec
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append() {
        assert_eq!(press_button(0, &Button::Append(3)), 3);
        assert_eq!(press_button(3, &Button::Append(3)), 33);
    }

    #[test]
    fn test_mult() {
        assert_eq!(press_button(0, &Button::Multiply(3)), 0);
        assert_eq!(press_button(3, &Button::Multiply(3)), 9);
    }

    #[test]
    fn test_div() {
        assert_eq!(press_button(118, &Button::Divide(7)), 16);
        assert_eq!(press_button(16, &Button::Divide(7)), 2);
    }

    #[test]
    fn test_replace() {
        assert_eq!(press_button(101, &Button::Replace(1, 8)), 808);
        assert_eq!(press_button(0, &Button::Replace(0, 8)), 8);
        assert_eq!(press_button(1000, &Button::Replace(0, 8)), 1888);
        assert_eq!(press_button(1010, &Button::Replace(1, 8)), 8080);
        assert_eq!(press_button(500, &Button::Replace(0, 8)), 588);
    }

    #[test]
    fn test_oct() {
        assert_eq!(press_button(123, &Button::Octal), 173);
        assert_eq!(press_button(173, &Button::Octal), 255);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(press_button(26, &Button::Backspace), 2);
        assert_eq!(press_button(2, &Button::Backspace), 0);
    }
}

fn main() -> Result<(), Error> {
    let input = fs::read_to_string("input.txt")
        .expect("Failed to read file");
    let split = input.split('[');
    let mut btns: Vec<Button> = vec![];
    for command_raw in split {
        let command = command_raw.trim().split(']').next().unwrap();
        if command.len() == 0 {
            continue;
        }
        
        let btn = extract_command(command);
        println!("btn={:?}", btn);
        btns.push(btn);
    }

    fn solve(
        value: i32,
        max_presses: i32,
        possible_values: &mut HashSet<i32>,
        btns: &Vec<Button>,
    ) {
        //println!("possible_values = {:?}", possible_values);
        if possible_values.contains(&value) && max_presses < 0 {
            return;
        }
        if value > 9999 {
            return;
        }
        possible_values.insert(value);
        //println!("inserted {value:?} {max_presses:?}");
        if max_presses == 0 {
            return;
        }
        for i in 0..btns.len() {
            //println!("pressing btn {:?}", btns[i]);
            solve(press_button(value, &btns[i]), max_presses - 1, possible_values, btns);
        }
    }

    let mut possible_values: HashSet<i32> = HashSet::new();
    solve(0, 3, &mut possible_values, &btns);
    println!("part 1={:?}", possible_values.iter().sum::<i32>());
    possible_values.clear();
    solve(0, -1, &mut possible_values, &btns);
    println!("part 2={:?}", possible_values.iter().sum::<i32>());

    Ok(())
}