# Scanner/Lexing short for Lexical anaylsis
- scanner job is to check if the source code can turn into the available tokens, if not then hit `syntax error`
- take the source code chars and turns it into `Lexemes`(words), and then categorize it to represent a meaningful thing to turn into a `token` that used for parsing(next step)
    - e.g of a lexeme is "(" that turns into a token "LeftParen"
- `lexical grammar` is the rules that determine how on a particular language group chars into tokens, if so the lang is clasiffied as a `regular language`
- identifiers can be user-defined(variables) or reserved keywords
- `literal` fixed value, and it's not like lexeme which is a raw string no matter what the word is
