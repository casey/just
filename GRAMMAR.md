justfile grammar
================

Justfiles are processed by a mildly context-sensitive tokenizer
and a recursive descent parser. The grammar is LL(k), for an
unknown but hopefully reasonable value of k.

tokens
------

```
BACKTICK            = `[^`]*`
INDENTED_BACKTICK   = ```[^(```)]*```
COMMENT             = #([^!].*)?$
DEDENT              = emitted when indentation decreases
EOF                 = emitted at the end of the file
INDENT              = emitted when indentation increases
LINE                = emitted before a recipe line
NAME                = [a-zA-Z_][a-zA-Z0-9_-]*
NEWLINE             = \n|\r\n
RAW_STRING          = '[^']*'
INDENTED_RAW_STRING = '''[^(''')]*'''
STRING              = "[^"]*" # also processes \n \r \t \" \\ escapes
INDENTED_STRING     = """[^(""")]*""" # also processes \n \r \t \" \\ escapes
LINE_PREFIX         = @-|-@|@|-
TEXT                = recipe text, only matches in a recipe body
```

Inside delimiters, including `()`, `[], `{}`, and `{{}}`, `COMMENT` and
`NEWLINE` are treated as whitespace.

grammar syntax
--------------

```
|   alternation
()  grouping
_?  option (0 or 1 times)
_*  repetition (0 or more times)
_+  repetition (1 or more times)
```

grammar
-------

```
justfile      : item* EOF

item          : alias
              | assignment
              | eol
              | export
              | function
              | import
              | module
              | recipe
              | set

eol           : NEWLINE
              | COMMENT NEWLINE

alias         : 'alias' NAME ':=' target eol

target        : NAME ('::' NAME)*

assignment    : NAME ':=' expression eol

export        : 'export' assignment

function      : NAME '(' parameters? ')' ':=' expression

parameters    : NAME ( ',' NAME )* ','?

set           : 'set' setting eol

setting       : 'allow-duplicate-recipes' boolean?
              | 'allow-duplicate-variables' boolean?
              | 'default-list' boolean?
              | 'default-script' boolean?
              | 'dotenv-command' ':=' string
              | 'dotenv-filename' ':=' string
              | 'dotenv-load' boolean?
              | 'dotenv-override' boolean?
              | 'dotenv-path' ':=' string
              | 'dotenv-required' boolean?
              | 'dry-run' ':=' string
              | 'export' boolean?
              | 'fallback' boolean?
              | 'guards' boolean?
              | 'ignore-comments' boolean?
              | 'indentation' ':=' string
              | 'lazy' boolean?
              | 'lists' boolean?
              | 'minimum-version' ':=' string
              | 'no-cd' boolean?
              | 'no-exit-message' boolean?
              | 'positional-arguments' boolean?
              | 'quiet' boolean?
              | 'script-interpreter' ':=' string_list
              | 'shell' ':=' string_list
              | 'tempdir' ':=' string
              | 'unstable' boolean?
              | 'windows-powershell' boolean?
              | 'windows-shell' ':=' string_list
              | 'working-directory' ':=' string

boolean       : ':=' ('true' | 'false')

string_list   : '[' string (',' string)* ','? ']'

import        : 'import' '?'? 'glob'? string? eol

module        : 'mod' '?'? NAME string? eol
              | 'mod' NAME '::' eol (NEWLINE* INDENT item+ DEDENT)?

expression    : disjunct || expression
              | disjunct

disjunct      : comparison && disjunct
              | comparison

comparison    : conjunct '==' conjunct
              | conjunct '!=' conjunct
              | conjunct '=~' conjunct
              | conjunct '!~' conjunct
              | conjunct

conjunct      : conditional
              | 'assert' '(' expression ',' expression ')'
              | '/' expression
              | value '+' expression
              | value '++' expression
              | value '/' expression
              | value

conditional   : 'if' expression '{' expression '}' alternative?

alternative   : 'else' conditional
              | 'else' '{' expression '}'

value         : '!' value
              | NAME '(' sequence? ')'
              | BACKTICK
              | INDENTED_BACKTICK
              | NAME
              | list
              | string
              | '(' expression ')'

list          : '[' (expression (',' expression)* ','?)? ']'

string        : 'x'? STRING
              | 'x'? INDENTED_STRING
              | 'x'? RAW_STRING
              | 'x'? INDENTED_RAW_STRING

sequence      : expression ',' sequence
              | expression ','?

recipe        : attributes* '@'? NAME parameter* variadic? ':' dependencies eol body?

attributes    : '[' attribute (',' attribute)* ']' eol

attribute     : NAME
              | NAME ':' string
              | NAME '(' string (',' string)* ')'

parameter     : '$'? NAME
              | '$'? NAME '=' value

variadic      : '*' parameter
              | '+' parameter

dependencies  : dependency* ('&&' dependency+)?

dependency    : target
              | '*'? '(' target argument* ')'

argument      : '*' value
              | expression

body          : INDENT line+ DEDENT

line          : LINE LINE_PREFIX? (TEXT | interpolation)+ NEWLINE
              | NEWLINE

interpolation : '{{' expression '}}'
```
