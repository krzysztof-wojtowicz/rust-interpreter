# Interpreter

Interpreter for a simple, custom language (`mini_lang`) made in Rust. Project for a Programming in Rust course @ MiNI WUT. Project deadline is 14.01.2027.

- [Instructions (PL)](./task_PL.pdf)
- [Full language specification](docs/SYNTAX.md)
- [Language Grammar (EBNF)](docs/GRAMMAR.md)

---

## Language overview

A small, statically typed language. Keywords have at most two letters, built-in types exactly one, and source files (`.mini`) use lowercase letters only (except in strings and comments). The program starts in the function `mn`.

## Project structure

| path           | content                                      |
|----------------|----------------------------------------------|
| `src/main.rs`  | entry point of the interpreter |
| `docs/`    | language specification, grammar                     |
| `ADDITIONS`    | list of implemented additional features      |
| `task_PL.pdf`  | project instructions                         |

---

**Author:** Krzysztof Wójtowicz<br>
**Course:** Programming in Rust (Programowanie w języku Rust) @ MiNI WUT
