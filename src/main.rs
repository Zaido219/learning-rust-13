// if condition is not met: print the board then exit program
use std::io::{self, Write};

#[derive(PartialEq, Clone, Copy)]
enum Cell {
    Empty,
    X,
    O,
}

// winning conditions
const WINNING_LINES: [[usize; 3]; 8] = [
    [0, 1, 2],
    [3, 4, 5],
    [6, 7, 8],
    [0, 3, 6],
    [1, 4, 7],
    [2, 5, 8],
    [0, 4, 8],
    [2, 4, 6],
];

fn main() {
    let mut board: [Cell; 9] = [Cell::Empty; 9];
    // let user pick which sides to play
    println!("Enter you side (X, O).");
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Cannot read input");
    let l_input = input.trim().to_lowercase();

    let mut player: Cell = Cell::Empty;
    match l_input.as_str() {
        "x" => player = Cell::X,
        "o" => player = Cell::O,
        _ => player = Cell::Empty,
    }
    // computer automatically gets assigned the opposing type
    let mut computer: Cell = Cell::Empty;
    if player == Cell::O {
        computer = Cell::X;
    } else {
        computer = Cell::O;
    }

    // game loop
    loop {
        // player goes first
        print!("\x1B[2J\x1B[1;1H");
        print_board(&board);
        io::stdout().flush().unwrap();

        loop {
            println!("Please choose where to put your mark.");

            let mut input: String = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Cannot read input");

            if assign_cell(player, &mut board, to_int(&input)) {
                break;
            } else {
                println!("Space is already taken. Please choose a different one.")
            }
        }
        io::stdout().flush().unwrap();
        // check for winning condition
        if is_winning(&board, player) {
            // check for winning condition
            println!("Player wins");
            break;
        }
        // computer turn
        loop {
            // computers turn
            let computer_cell: usize = rand::random_range(0..9);

            if assign_cell(computer, &mut board, computer_cell) {
                break;
            }
        }
        io::stdout().flush().unwrap();
        // check for winning condition
        if is_winning(&board, computer) {
            // check for winning condition
            println!("Computer wins");
            break;
        }
    }
}

fn assign_cell(player: Cell, board: &mut [Cell; 9], cell: usize) -> bool {
    // check if the selected cell is empty
    if is_empty(cell, &board) {
        // if not assign that cell to whoever picks it
        board[cell] = player;
        return true;
    } else {
        return false;
    }
}
fn to_int(input: &str) -> usize {
    let int: usize = input.trim().parse::<usize>().unwrap();
    int
}

fn is_empty(cell: usize, board: &[Cell; 9]) -> bool {
    if board[cell] == Cell::Empty {
        return true;
    }
    false
}

fn is_winning(board: &[Cell; 9], player: Cell) -> bool {
    for line in WINNING_LINES {
        if board[line[0]] == player && board[line[1]] == player && board[line[2]] == player {
            return true;
        }
    }

    false
}

fn print_board(board: &[Cell; 9]) {
    for row in board.chunks(3) {
        for cell in row {
            let picture = match cell {
                Cell::Empty => ".",
                Cell::X => "X",
                Cell::O => "O",
            };

            print!("{}", picture);
        }
        println!();
    }
}
