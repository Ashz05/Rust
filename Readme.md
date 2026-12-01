# Rust Start (`rust_start`)

A structured Rust learning repository (`edition = "2024"`) organized by core language topics. Each topic folder contains hands-on runnable `.rs` examples configured as Cargo binaries alongside a topic `Readme.md`.

---

## Prerequisites

- [Rust &amp; Cargo](https://www.rust-lang.org/tools/install) installed (`rustc` / `cargo`)

## How to Run

Because this package defines multiple binary targets in [`Cargo.toml`](./Cargo.toml), run any topic individually with `--bin`:

```powershell
cargo run --bin <binary_name>
```

For example:

```powershell
cargo run --bin rust_start       # Runs src/main.rs
cargo run --bin rs_variables     # Runs src/rs_variables/rs_variables.rs
cargo run --bin rs_ownership     # Runs src/rs_ownership/rs_ownership.rs
```

---

## Repository Overview

### Root Files

| File                            | Purpose / Key Components                                                                           |
| :------------------------------ | :------------------------------------------------------------------------------------------------- |
| [`Cargo.toml`](./Cargo.toml)   | Package manifest (`rust_start v0.1.0`, `edition = "2024"`) and `bin = [...]` target mappings |
| [`Cargo.lock`](./Cargo.lock)   | Auto-generated Cargo lockfile                                                                      |
| [`.gitignore`](./.gitignore)   | Ignores `/target` build artifacts                                                                |
| [`src/main.rs`](./src/main.rs) | Default binary (`rust_start`); `main()` prints the welcome banner                              |

---

## Topic Modules & File Breakdown

### 1. Variables — `src/rs_variables/`

- **[`rs_variables.rs`](./src/rs_variables/rs_variables.rs)** (`--bin rs_variables`)
  - `variables()`: Immutable `let` binding and string formatting
  - `user_details()`: Multiple ordered `{}` placeholders in `println!`
  - `change_variables()`: Mutability using `let mut`
  - `main()`: Runs all variable demos
- **[`Readme.md`](./src/rs_variables/Readme.md)**: Notes on `let` declarations and ordered `{}` placeholders

### 2. Data Types — `src/rs_datatypes/`

- **[`rs_datatypes.rs`](./src/rs_datatypes/rs_datatypes.rs)** (`--bin rs_datatypes`)
  - `datatypes()`: Type-inferred integer, float, `char`, `bool`, and `&str`
  - `number_types()`: Explicit signed (`i32`), unsigned (`u32`), and float (`f32`) types
  - `character_type()`: Single Unicode character (`char`)
  - `string_type()`: Mutable string slice (`&str`) reassignment
  - `boolean_type()`: Conditional update of `bool` flags
  - `main()`: Runs all data type demos
- **[`Readme.md`](./src/rs_datatypes/Readme.md)**: Summary of Rust's basic type groups

### 3. Constants — `src/rs_constants/`

- **[`rs_constants.rs`](./src/rs_constants/rs_constants.rs)** (`--bin rs_constants`)
  - `create_constant()`: Declaring `const` items (`BIRTH_YEAR`, `MINUTES_PER_HOUR`) with mandatory type annotations
  - `main()`: Entry point
- **[`Readme.md`](./src/rs_constants/Readme.md)**: `const` rules, `UPPER_CASE` naming conventions, and `const` vs `let` comparison table

### 4. Operators — `src/rs_operators/`

- **[`rs_operators.rs`](./src/rs_operators/rs_operators.rs)** (`--bin rs_operators`)
  - `arithmetic_operators()`: Basic math operators (`+`, `-`, `*`, `/`, `%`)
  - `assignment_operators()`: Compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`)
  - `comparison_operators()`: Equality and relational checks (`==`, `!=`, `<`, `>=`)
  - `logical_operators()`: Boolean logic (`&&`, `!`) across `if / else if / else`
  - `main()`: Runs all operator examples
- **[`Readme.md`](./src/rs_operators/Readme.md)**: Quick reference for arithmetic operators

### 5. Booleans — `src/rs_booleans/`

- **[`rs_bool.rs`](./src/rs_booleans/rs_bool.rs)** (`--bin rs_booleans`)
  - `employee_details()`: Derives `bool` flags (`isSeniorEmployee`, `isManager`) from conditions and evaluates roles with `&&` / `!`
  - `main()`: Entry point
- **[`Readme.md`](./src/rs_booleans/Readme.md)**: Introduction to the `bool` type (`true` / `false`)

### 6. Conditionals — `src/rs_conditionals/`

- **[`rs_ifelse.rs`](./src/rs_conditionals/rs_ifelse.rs)** (`--bin rs_conditionals`)
  - `conditionals_statements()`: `if / else` as value-returning expressions and nested `if / else if / else` access checks
  - `main()`: Entry point
- **[`Readme.md`](./src/rs_conditionals/Readme.md)**: Comparison operators, branching syntax, and `if..else` return-type matching

### 7. Pattern Matching (`match`) — `src/rs_match/`

- **[`rs_match.rs`](./src/rs_match/rs_match.rs)** (`--bin rs_match`)
  - `match_statements(days: i32)`: Maps day numbers `1..=7` to weekday names with `_` fallback
  - `multiple_match(days: i32)`: Multi-pattern arms (`1 | 2 | 3 | 4 | 5`) for weekdays vs weekends
  - `main()`: Entry point
- **[`Readme.md`](./src/rs_match/Readme.md)**: Explanation of `match` arms (`=>`) and wildcard `_`

### 8. Loops — `src/rs_loops/`

- **[`rs_loop.rs`](./src/rs_loops/rs_loop.rs)** (`--bin rs_loops`)
  - `loops()`: Infinite `loop` stopped with `break`
  - `loop_return()`: Returning a value from a `loop` using `break count`
  - `while_loop()`: Conditional iteration with `while`
  - `for_loop()`: Exclusive (`1..6`) vs inclusive (`1..=6`) range iteration
  - `main()`: Entry point
- **[`Readme.md`](./src/rs_loops/Readme.md)**: Overview of `loop`, `while`, and `for`

### 9. Functions & Scope — `src/rs_functions/`

- **[`rs_function.rs`](./src/rs_functions/rs_function.rs)** (`--bin rs_func`)
  - `print_number`, `summation`: Typed parameters
  - `add_one`, `plus_one`: Return types (`-> i32`), mutable parameters, and implicit expression returns
  - `diff_func`: Statements vs expressions (`let` bindings)
  - `diverging_fn`: Never-returning (`!`) function using `panic!`
  - `main()`: Also demonstrates function pointers (`fn(i32) -> i32`)
- **[`rs_scope.rs`](./src/rs_functions/rs_scope.rs)** (`--bin rs_scope`)
  - `fnMessage` (`static`), `myFunction()`, `variable_block()`, `main()`: Global `static`, function scope, and inner block `{}` lifetimes
- **[`Readme.md`](./src/rs_functions/Readme.md)**: Function declaration, invocation, and `->` return types

### 10. Strings — `src/rs_strings/`

- **[`rs_strings.rs`](./src/rs_strings/rs_strings.rs)** (`--bin rs_strings`)
  - `fnString()`, `change_string()`: Heap-allocated `String`, reassignment vs in-place `push_str()`, and `{:p}` pointer inspection
  - `memory_pointer(entity: &str)`: Raw pointer inspection via `std::ptr::addr_of!`
  - `concatenate_string()`: Combining strings with `format!` vs `+` and `&str`
  - `str_length(&str)` & `string_length(String)`: Measuring lengths with `.len()`
  - `main()`: Runs all string demos
- **[`Readme.md`](./src/rs_strings/Readme.md)**: Differences between `&str` slices and owned `String`

### 11. Ownership & Borrowing — `src/rs_ownership/`

- **[`rs_ownership.rs`](./src/rs_ownership/rs_ownership.rs)** (`--bin rs_ownership`)
  - `main()`: Demonstrates move semantics for `String` (stack `&a` vs heap `.as_ptr()` addresses), `Copy` behavior for `i32`/`char`, and `.clone()`
- **[`rs_borrowing.rs`](./src/rs_ownership/rs_borrowing.rs)** (`--bin rs_borrow`)
  - `borrow_location()`: Borrowing via immutable reference (`&x`) without moving ownership
  - `clone_location()`: Deep copying with `.clone()`
  - `ownership_location()`: Ownership move and reinitialization
  - `main()`: Runs all borrowing/ownership examples
- **[`Readme.md`](./src/rs_ownership/Readme.md)**: Core ownership rules, move vs copy examples

### 12. Data Structures *(In Progress)* — `src/rs_datastructures/`

- **[`rs_datastructures.rs`](./src/rs_datastructures/rs_datastructures.rs)** (`--bin rs_datastructures`)
  - `main()`: Planned coverage for arrays, vectors, tuples, and hashmaps *(currently WIP)*
- **[`Readme.md`](./src/rs_datastructures/Readme.md)**: *(Empty — ready for notes)*

---

## Quick Reference: All Binaries

| Binary Name (`--bin`) | Entry File                                                                                    | Topic                        |
| :---------------------- | :-------------------------------------------------------------------------------------------- | :--------------------------- |
| `rust_start`          | [`src/main.rs`](./src/main.rs)                                                               | Project entry                |
| `rs_variables`        | [`src/rs_variables/rs_variables.rs`](./src/rs_variables/rs_variables.rs)                     | Variables & mutability       |
| `rs_datatypes`        | [`src/rs_datatypes/rs_datatypes.rs`](./src/rs_datatypes/rs_datatypes.rs)                     | Primitive data types         |
| `rs_constants`        | [`src/rs_constants/rs_constants.rs`](./src/rs_constants/rs_constants.rs)                     | Constants                    |
| `rs_operators`        | [`src/rs_operators/rs_operators.rs`](./src/rs_operators/rs_operators.rs)                     | Operators                    |
| `rs_booleans`         | [`src/rs_booleans/rs_bool.rs`](./src/rs_booleans/rs_bool.rs)                                 | Booleans                     |
| `rs_conditionals`     | [`src/rs_conditionals/rs_ifelse.rs`](./src/rs_conditionals/rs_ifelse.rs)                     | `if / else` conditionals   |
| `rs_match`            | [`src/rs_match/rs_match.rs`](./src/rs_match/rs_match.rs)                                     | `match` expressions        |
| `rs_loops`            | [`src/rs_loops/rs_loop.rs`](./src/rs_loops/rs_loop.rs)                                       | `loop`, `while`, `for` |
| `rs_func`             | [`src/rs_functions/rs_function.rs`](./src/rs_functions/rs_function.rs)                       | Functions & pointers         |
| `rs_scope`            | [`src/rs_functions/rs_scope.rs`](./src/rs_functions/rs_scope.rs)                             | Variable scope               |
| `rs_strings`          | [`src/rs_strings/rs_strings.rs`](./src/rs_strings/rs_strings.rs)                             | `&str` & `String`        |
| `rs_ownership`        | [`src/rs_ownership/rs_ownership.rs`](./src/rs_ownership/rs_ownership.rs)                     | Ownership & moves            |
| `rs_borrow`           | [`src/rs_ownership/rs_borrowing.rs`](./src/rs_ownership/rs_borrowing.rs)                     | Borrowing & `.clone()`     |
| `rs_datastructures`   | [`src/rs_datastructures/rs_datastructures.rs`](./src/rs_datastructures/rs_datastructures.rs) | Data structures *(WIP)*    |

---

## Template for Adding a New Topic

1. Create `src/rs_<topic>/rs_<topic>.rs` and `src/rs_<topic>/Readme.md`.
2. Register the binary inside `bin = [...]` in [`Cargo.toml`](./Cargo.toml):
   ```toml
   { name = "rs_<topic>", path = "src/rs_<topic>/rs_<topic>.rs" },
   ```
3. Append a new section above using this format:



### N. <Topic Title></topic> — `src/rs_<topic>/`

- **[`rs_<topic>.rs`](<./src/rs_<topic></topic>/rs_<topic></topic>.rs>)** (`--bin rs_<topic>`)
  - `<fn_name>()`: <Short summary of what it demonstrates></short>
  - `main()`: Entry point
- **[`Readme.md`]**: Summary of topic notes
