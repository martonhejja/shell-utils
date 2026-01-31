# shell-utils
### Designation: `P1`

This is a small test project that showcases basic programming in Rust.

## Funtions
Use these functions as subcommands: 

- `wc [-n | -l | -b] $file`: <br>
Outputs number of words (default) / lines / bytes in a file

- `(head | tail) [-n N] $file`: <br>
Outputs first / last N (default = 5) lines of a file

- `grep $pattern $file`: <br>
Prints lines containg provided substring from a file

- `calc $expr`: <br>
Evaluates a mathematical expression. All operations use the type *f64*. Supported functions, in precedence:
  - Addition (+), Subtraction (-)
  - Multiplication (*), Division (/)
  - Exponentiation (^)
  - Parentheses