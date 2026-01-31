use clap::{Args, Parser, Subcommand};
use regex::Regex;
use std::{
	collections::VecDeque,
	fs::File,
	io::{BufRead, BufReader},
	path::PathBuf,
	vec,
};

const DEFAULT_LINES: usize = 5;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
	#[command(subcommand)]
	command: Commands,
}
#[derive(Subcommand)]
enum Commands {
	/// Outputs the number of words (default) / lines / bytes in a file
	Wc {
		#[command(flatten)]
		mode: WcMode,
		/// The file to be examined
		file: PathBuf,
	},
	/// Outputs first N lines of a file
	Head {
		/// Number of lines to read
		#[arg(short, default_value_t = DEFAULT_LINES)]
		num: usize,
		/// The file to be examined
		file: PathBuf,
	},
	/// Outputs last N lines of a file
	Tail {
		/// Number of lines to read
		#[arg(short, default_value_t = DEFAULT_LINES)]
		num: usize,
		/// The file to be examined
		file: PathBuf,
	},
	/// Outputs lines of a file containing a given substring
	Grep {
		/// The pattern to search for
		pattern: String,
		/// The file to be examined
		file: PathBuf,
	},
	/// Evaluates a mathematical expression
	Calc {
		/// The expression to evaluate
		#[arg(value_name = "EXPR")]
		expression: String,
	},
}
#[derive(Args)]
#[group(required = false, multiple = false)]
struct WcMode {
	/// Count words (default)
	#[arg(short = 'n')]
	words: bool,

	/// Count lines
	#[arg(short)]
	lines: bool,

	/// Count characters
	#[arg(short)]
	chars: bool,
}

fn main() {
	let args = Cli::parse();
	for line in match args.command {
		Commands::Wc { mode, file } => wc(mode, file),
		Commands::Head { num, file } => head(num, file),
		Commands::Tail { num, file } => tail(num, file),
		Commands::Grep { pattern, file } => grep(pattern, file),
		Commands::Calc { expression } => calc(&expression),
	} {
		println!("{line}");
	}
}

fn wc(mode: WcMode, filename: PathBuf) -> Vec<String> {
	let file = File::open(filename).unwrap();
	let reader = BufReader::new(file);
	let mut acc = 0;

	for line in reader.lines() {
		let line = line.unwrap();
		if mode.chars {
			acc += line.chars().count() + 1;
		} else if mode.lines {
			acc += 1;
		} else {
			acc += line.split_whitespace().count();
		}
	}

	vec![acc.to_string()]
}

fn head(num: usize, filename: PathBuf) -> Vec<String> {
	let file = File::open(filename).unwrap();
	let reader = BufReader::new(file);
	reader
		.lines()
		.take(num)
		.collect::<Result<Vec<_>, _>>()
		.unwrap()
}

fn tail(num: usize, filename: PathBuf) -> Vec<String> {
	let file = File::open(filename).unwrap();
	let reader = BufReader::new(file);

	let mut buf = VecDeque::with_capacity(num);
	for line in reader.lines() {
		let line = line.unwrap();
		if buf.len() == num {
			buf.pop_front();
		}
		buf.push_back(line);
	}

	buf.into()
}

fn grep(pattern: String, filename: PathBuf) -> Vec<String> {
	let file = File::open(filename).unwrap();
	let reader = BufReader::new(file);
	let mut ret = vec![];

	let mut counter = 1;
	for line in reader.lines() {
		let line = line.unwrap();
		if let Some(_) = line.find(&pattern) {
			ret.push(format!("{counter}: {line}"));
		}
		counter += 1;
	}

	ret
}

/// Returns the operator precedence of mathematical expressions for a single operator
fn get_precedence(op: &str) -> usize {
	match op {
		"+" | "-" => 1,
		"*" | "/" => 2,
		"^" => 3,
		_ => 0,
	}
}
fn calc(expression: &str) -> Vec<String> {
	let mut out = Vec::new();
	let mut op = VecDeque::new();

	// This handles negative doubles and all basic operations up to exponentiation
	let re = Regex::new(r"(-?\d+\.?\d*|\+|\-|\*|\/|\^|\(|\))").unwrap();
	// Check for invalid expressions
	for item in re.split(expression) {
		if !item.trim().is_empty() {
			panic!("Regex error!");
		}
	}

	// Dijkstra's Shunting Yard Algorithm
	'outer: for token in re.find_iter(expression) {
		let token = token.as_str();

		// Number
		if let Ok(_) = token.parse::<f64>() {
			out.push(token);
			continue;
		}

		// NaN
		// String here is ASCII and is guaranteed to be convertible to a char

		// Special cases: ()
		if token == "(" {
			op.push_front(token);
			continue;
		}
		if token == ")" {
			while let Some(top) = op.pop_front() {
				if top == "(" {
					continue 'outer;
				}
				out.push(top);
			}
			panic!("Unmatched ')'!");
		}

		// Valid operation
		while let Some(top) = op.front() {
			let p = get_precedence(token);
			let top_p = get_precedence(top);
			if p >= top_p {
				break;
			}
			out.push(op.pop_front().unwrap());
		}
		op.push_front(token);
	}

	// Pop remaining operators
	while let Some(token) = op.pop_front() {
		if token == "(" {
			panic!("Unmatched '('!");
		}
		out.push(token);
	}

	// Parse RPN expression
	let mut stack = VecDeque::new();
	for token in out {
		// Number
		if let Ok(num) = token.parse::<f64>() {
			stack.push_front(num);
			continue;
		}
		// Operator
		let second = stack.pop_front().unwrap();
		let first = stack.pop_front().unwrap();
		let new_val = match token {
			"+" => first + second,
			"-" => first - second,
			"*" => first * second,
			"/" => first / second,
			"^" => first.powf(second),
			_ => 0.0,
		};
		stack.push_front(new_val);
	}
	if stack.len() > 1 {
		panic!("Excess numbers!");
	}
	
	// Result will be at the top of the stack
	vec![stack.front().unwrap().to_string()]
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Tests the [calc](super::calc) function with the expression at [https://en.wikipedia.org/wiki/Shunting_yard_algorithm]
	#[test]
	fn test_eval() {
		assert_eq!(
			calc("3 + 4 * 2 / ( 1 - 5 ) ^ 2 ^ 3"),
			vec!["3.0001220703125"]
		);
	}
}
