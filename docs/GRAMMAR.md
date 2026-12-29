# Grammar for mini_lang

## EBNF notation

| notation     | meaning                                             |
|--------------|-----------------------------------------------------|
| `a = b ;`    | definition: rule `a` consists of `b`                |
| `a , b`      | sequence: `a` followed by `b`                       |
| `a \| b`     | alternative: `a` or `b`                             |
| `[ a ]`      | optional: `a` zero or one time                      |
| `{ a }`      | repetition: `a` zero or more times                  |
| `( a )`      | grouping                                            |
| `"+"`        | terminal: a token written exactly like this         |
| `NUMBER`     | terminal: a token with a value (`NUMBER`, `STRING`, `IDENTIFIER`) |
| `EOF`        | terminal: end of the file, a token without text     |
| `expression` | non-terminal: a reference to another rule           |

Terminals correspond to the variants of `TokenType` in `src/token.rs`.

The grammar is split into sections only for readability. The start rule is `program`.
It does not cover structs, threads and mutexes yet.

## Program

```
program         = { declaration | function } , EOF ;

function        = "fn" , IDENTIFIER , "(" , [ parameters ] , ")" , "->" , type , block ;
parameters      = variable , { "," , variable } ;
```

- `mn` is an ordinary `IDENTIFIER` here. The type checker verifies that it exists and has the right signature.

## Statements

```
block           = "{" , { statement } , "}" ;
statement       = declaration | assignment | break | continue | return | print
                    | ( expression , ";" ) | block | if | while | for ;

declaration     = ( "vr" | "vl" ) , variable , "=" , expression , ";" ;
assignment      = target , ( "=" | "+=" | "-=" | "*=" | "/=" ) , expression , ";" ;
target          = IDENTIFIER , { "[" , expression , "]" } ;

break           = "br" , ";" ;
continue        = "ct" , ";" ;
return          = "rn" , [ expression ] , ";" ;
print           = "pt" , expression , ";" ;

if              = "if" , expression , block ,
                    { "el" , "if" , expression , block } ,
                    [ "el" , block ] ;
while           = "wh" , expression , block ;
for             = "fr" , ( "_" | variable ) , "in" ,
                    expression , ".." , expression , block ;
```

Checked by the parser, not expressed in the grammar:

- An `expression` used as a statement must be a call: `f(x);` is correct, `1 + 2;` is a syntax error.
- `br` and `ct` are allowed only inside a loop.
- Parentheses are not kept in the AST, so a `target` in parentheses is accepted: `(x) = 1;` means `x = 1;`.

## Expressions

Rules go from the weakest binding operators to the strongest.

```
expression      = or ;
or              = and , { "||" , and } ;
and             = equality , { "&&" , equality } ;
equality        = comparison , [ ( "==" | "!=" ) , comparison ] ;
comparison      = term , [ ( "<" | "<=" | ">" | ">=" ) , term ] ;
term            = factor , { ( "+" | "-" ) , factor } ;
factor          = unary , { ( "*" | "/" ) , unary } ;
unary           = ( ( "-" | "!" | "@" ) , unary ) | postfix ;
postfix         = primary , { ( "[" , expression , "]" )
                    | ( "." , IDENTIFIER )
                    | ( "(" , [ arguments ] , ")" ) } ;
primary         = NUMBER | STRING | IDENTIFIER | "tr" | "fl"
                    | ( "[" , [ arguments ] , "]" )
                    | ( "(" , expression , ")" ) ;

arguments       = expression , { "," , expression } ;
```

- `equality` and `comparison` use `[ ]` instead of `{ }`, because comparisons cannot be chained.

## Types & Variables

```
variable        = IDENTIFIER , ":" , type ;
type            = "i" | "b" | "s" | "v" | ( "[" , type , "]" ) ;
```

- `v` makes sense only as a return type. The type checker rejects it elsewhere (`vr x:v`, `[v]`).
