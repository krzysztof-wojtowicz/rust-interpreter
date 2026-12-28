# mini_lang — language specification

A small, statically typed language with short keywords. Source files use the `.mini` extension.

```
fn mn() -> v {
    vr x1:i = 0;
    vr x2:i = 1;
    fr _ in 0..10 {
        vl tmp:i = x2;
        x2 += x1;
        x1 = tmp;
    }
    pt x1.i2s();    # 10th fibonacci number
}
```

## 1. Lexical structure

**Characters.** Strings and comments may contain any characters. The rest of the file may contain only `a`–`z`, `0`–`9`, `_`,
whitespace and the symbols below. Anything else (e.g. uppercase letters) is a lexical error.

```
+ - * / = ! < > & | ( ) [ ] { } . , : ; @ # "
```

Whitespace only separates tokens. The lexer always takes the longest matching token.

**Comments** go from `#` to the end of the line (`#` inside a string is an ordinary character).

**Identifiers** start with a letter, followed by letters, digits and `_`. They cannot be keywords.
A single `_` is a separate token, allowed only as the loop variable.

**Keywords**

| category     | keywords |
|--------------|----------|
| types        | `i` int, `b` bool, `s` string, `v` void, `m` mutex, `t` thread |
| declarations | `vr` mutable variable, `vl` immutable variable, `fn` function, `st` struct, `sf` self |
| control flow | `if`, `el` else, `wh` while, `fr` for, `in`, `br` break, `ct` continue, `rn` return |
| literals     | `tr` true, `fl` false |
| other        | `go` start a thread, `jn` join a thread, `pt` print |

**Literals**
- Integers: decimal digits only; must fit into a 64-bit signed integer (otherwise a lexical error). `-5` is unary minus applied to `5`.
- Strings: `"..."`, may span multiple lines. There are no escapes: `\` is an ordinary character and a string cannot contain `"`.
  A missing closing `"` is a lexical error.
- Arrays: `[1, 2, 3]`. `[]` takes its type from the context (`vr a:[i] = [];`); without a known type it is a type error.

**Operators and punctuation**

```
+  -  *  /  =  +=  -=  *=  /=  ==  !=  <  <=  >  >=  &&  ||  !  @
.  ..  ->  :  ,  ;  (  )  [  ]  {  }  _
```

## 2. Types

| type   | meaning |
|--------|---------|
| `i`    | 64-bit signed integer |
| `b`    | bool |
| `s`    | immutable string; a character is a string of length 1 |
| `v`    | no value, used as a return type |
| `[T]`  | array of `T` |
| `t<T>` | handle of a thread returning `T` |
| `m`    | mutex |
| `name` | struct; the name has at least 2 characters |

- Types are always written explicitly: variables, parameters, return values, struct fields, loop variables.
- Types must match exactly, there are no implicit conversions.
- The whole program is type-checked before it runs.

**Value semantics.** Assigning, passing, returning and `go` copy the value, including arrays and structs.
Exceptions: a copy of `m` or `t<T>` is the same mutex or thread, and methods modify their object through `sf` (section 6).

```
vr a:[i] = [1, 2, 3];
vr b:[i] = a;
b[0] = 9;          # a is still [1, 2, 3]
```

## 3. Expressions

From the strongest binding to the weakest:

| operators | operands → result | associativity |
|-----------|-------------------|---------------|
| `f(...)`, `a[k]`, `x.name`, `x.f(...)` | | left |
| `-x`, `!x`, `@x` (length), `jn h` | `i`→`i`, `b`→`b`, `[T]` or `s`→`i`, `t<T>`→`T` | prefix |
| `*` `/` | `i`→`i` | left |
| `+` `-` | `i`→`i`; `+` also `s`→`s` | left |
| `<` `<=` `>` `>=` | `i`→`b` | none |
| `==` `!=` | `i`, `b` or `s`→`b` | none |
| `&&` | `b`→`b` | left |
| `\|\|` | `b`→`b` | left |

- Comparisons cannot be chained: `a < b < c` and `a == b == c` are syntax errors.
- Parentheses group expressions.
- Evaluation goes left to right; `&&` and `||` evaluate the right side only if needed.
- `a[k]` gives an array element or a character of a string; `k` has type `i`.
- `x.f(a)` calls the method `f` of `x`; if there is none, it means `f(x, a)`: `42.i2s()` is `i2s(42)`.
- `/` rounds towards zero.
- Runtime errors: division by zero, integer overflow, index out of bounds.

## 4. Statements

Statements end with `;`, except those ending with a `{ }` block. Braces are mandatory, conditions have type `b` and need no parentheses.

| statement | example |
|-----------|---------|
| declaration | `vr x:i = 1;` `vl y:i = 2;` |
| assignment | `x = 1;` `a[k].x += 2;` |
| condition | `if c { ... } el if d { ... } el { ... }` |
| while | `wh c { ... }` |
| for | `fr k:i in a..b { ... }` `fr _ in a..b { ... }` |
| break, continue | `br;` `ct;` |
| return | `rn x;` `rn;` |
| print | `pt "abc";` |
| block | `{ ... }` |
| expression | `f(x);` `x.f();` `jn h;` |

- **Declaration:** the initial value is mandatory.
- **Assignment** is not an expression. The target is a variable, an element, a field or a chain of these; anything else is a syntax error.
  A `vl` value cannot be changed at all, including its elements and fields. Characters of a string cannot be assigned.
- **Compound assignment:** `x += e` works like `x = x + e`, but the target is evaluated once.
  For arrays, `a += x;` appends the element `x` at the end (there is no `a + x`).
- **For** goes from `a` to `b - 1`. The bounds have type `i` and are evaluated once; if `a >= b`, there are no iterations.
  The loop variable is immutable and exists only inside the loop.
- **`br` and `ct`** affect the innermost loop (`wh` or `fr`); outside a loop they are a syntax error.
- **`pt`** accepts only `s` and always adds a newline.
- **Expression statements:** only calls and `jn`; anything else (`1 + 2;`) is a syntax error.

## 5. Functions and program structure

```
vl limit:i = 10;

fn add(a:i, b:i) -> i {
    rn a + b;
}

fn mn() -> v {
    pt limit.add(5).i2s(); # the same as pt i2s(add(limit, 5));
}
```

- The top level contains only `fn`, `st` and global variables.
- The program starts in `fn mn() -> v` or `fn mn(args:[s]) -> v` (command-line arguments). If it is missing or has a different signature, the program does not start.
- The return type is mandatory, also `-> v`.
- Functions, structs and globals can be used only after their definition. Recursion is allowed, mutual recursion is not.
- Globals are initialized in file order, before `mn`.
- Parameters are immutable.
- A function not returning `v` must end with `rn expr;`, or with a block or an `if` with `el` whose every branch ends this way. Loops do not count.
  In functions returning `v`, `rn;` is optional.
- Too deep recursion is a runtime error.
- A trailing comma in parameters, arguments and arrays is a syntax error.

**Scopes.** Every block creates a scope. A function sees its own locals and the globals.
Declaring a name that is already visible is a type error; separate blocks may reuse a name.

**Built-in functions** (their names cannot be reused):

| function | type | description |
|----------|------|-------------|
| `i2s`    | `(i) -> s` | int to string |
| `b2s`    | `(b) -> s` | bool to string |
| `s2i`    | `(s) -> i` | string to int; runtime error if it is not a number |
| `m_init` | `() -> m`  | new, unlocked mutex |
| `lock`   | `(m) -> v` | lock, waiting until the mutex is free |
| `unlock` | `(m) -> v` | unlock |

## 6. Structs and methods

```
st point {
    x:i;
    y:i;

    fn sum() -> i {
        rn sf.x + sf.y;
    }

    fn move_by(dx:i) -> v {
        sf.x += dx;
    }
}

fn mn() -> v {
    vr p:point = point(3, 5);
    p.move_by(2);
    pt p.sum().i2s();    # 10
}
```

- Fields come first, methods after them.
- `name(...)` creates a struct from the values of all fields, in the order of the definition.
  It looks like a call, so the type checker tells them apart by the name; a struct and a function cannot share one.
- A field and a method of one struct cannot share a name.
- A struct cannot contain itself directly, only through an array (`next:[node];`).
- `sf` is the object the method was called on, available only in methods. A method can call itself and earlier methods with `sf.g()`.
- `sf` is a copy, written back to its place (`p`, `a[k]`, `q.field`) when the method ends. If the object is not a place (`make().f()`), changes are lost.
- Calling a method that assigns to `sf` on a `vl` value is a type error.

## 7. Threads and mutexes

```
vr mtx:m = m_init();
vr total:i = 0;

fn work(k:i) -> i {
    mtx.lock();
    total += k;
    mtx.unlock();
    rn k * 2;
}

fn mn() -> v {
    vl h:t<i> = go work(21);
    pt i2s(jn h);        # 42
}
```

- `go f(x)` or `go p.f(x)` evaluates the arguments, runs the call in a new OS thread and returns its handle.
  Without a call after `go` it is a syntax error; creating a struct there is a type error.
- `jn h` waits for the thread and returns its result; it can be repeated and gives the same result.
- Threads share only globals. `go p.f()` works on a copy of `p`, without writing `sf` back.
- Unsynchronized access to globals may give wrong results, but does not crash.
- The program ends when `mn` and all threads have finished. A runtime error in any thread stops the whole program.
- A mutex can be a global, a parameter or a field.
- Runtime errors: `lock` of a mutex already held by the same thread, `unlock` of a mutex that is free or held by another thread.

## 8. Errors

Errors are lexical, syntax, type or runtime. The first three are reported before the program runs and all errors from file.
For runtime only the first error is reported:

```
error[line:col]: <message>
  <source line>
      ^
```

- A runtime error points at the operator that caused it.
- Tabs from the source line are copied into the caret line.
- The interpreter never handles errors with a Rust `panic`.

## 9. Running

- `interpreter program.mini [args...]` runs a file; other extensions are an error.
- `interpreter` without arguments starts the REPL.
- Exit code: 0 on success, 1 on any error.

## 10. Planned additional features

`hand_parser`, `types`, `caret_errors`, `for_loops`, `structs`, `methods`, `args`, `stdin`, `file_io`, `repl`
