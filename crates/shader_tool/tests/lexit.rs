// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT

//! Tests of the lexer. The original has none of its own: the token lists here are worked out by hand from its rules,
//! and `same_as_the_original` holds hashes taken from the original lexer itself.

#![allow(clippy::indexing_slicing)]

use shader_tool::lexit::identifier::{IdentifierMap, KeywordTable};
use shader_tool::lexit::tables::CHAR_CLASS_TABLE;
use shader_tool::lexit::{CharClass, TokenBuffer, TokenType};

/// `LexerBase::bsl_char_class_table`: new lines are whitespace, angle brackets stand alone.
fn bsl_table() -> [CharClass; 128] {
    let mut table = CHAR_CLASS_TABLE;
    table[b'\n' as usize] = CharClass::WhiteSpace;
    table[b'<' as usize] = CharClass::Separator;
    table[b'>' as usize] = CharClass::Separator;
    table
}

/// Type (as its character) and text of each token.
fn list(buf: &TokenBuffer) -> Vec<(char, &str)> {
    buf.tokens().map(|tok| (tok.type_().0 as char, tok.str())).collect()
}

/// The full lexer of BSL.
fn bsl(text: &str) -> TokenBuffer {
    let mut buf = TokenBuffer::new(text, &bsl_table());
    buf.merge_complex_literals(true);
    buf
}

/// The lexer of expressions.
fn plain(text: &str) -> TokenBuffer {
    let mut buf = TokenBuffer::new(text, &CHAR_CLASS_TABLE);
    buf.merge_complex_literals(false);
    buf
}

/// The texts of the tokens.
fn texts(buf: &TokenBuffer) -> Vec<&str> {
    buf.tokens().map(|tok| tok.str()).collect()
}

#[test]
fn boundaries() {
    // The example of the original's comments.
    let buf = TokenBuffer::new("int i2 = 0.0f; i2++;", &CHAR_CLASS_TABLE);
    let expected = [
        ('A', "int"),
        ('A', "i2"),
        ('=', "="),
        ('1', "0"),
        ('.', "."),
        ('1', "0f"),
        (';', ";"),
        ('A', "i2"),
        ('+', "++"),
        (';', ";"),
    ];
    assert_eq!(list(&buf), expected);
    assert_eq!(buf.size(), 10);
    assert_eq!(buf.offsets[..11], [0, 4, 7, 9, 10, 11, 13, 15, 17, 19, 20]);
    assert_eq!(buf.offsets_end[..10], [3, 6, 8, 10, 11, 13, 14, 17, 19, 20]);
    assert_eq!(buf.lengths[..10], [3, 2, 1, 1, 1, 2, 1, 2, 2, 1]);
    let whole: Vec<_> = buf.tokens().map(|tok| tok.str_with_whitespace()).collect();
    assert_eq!(whole, ["int ", "i2 ", "= ", "0", ".", "0f", "; ", "i2", "++", ";"]);
    assert!(buf.get(0).followed_by_whitespace());
    assert!(!buf.get(3).followed_by_whitespace());
    assert!(buf.get(10).is_invalid());
    assert!(buf.get(-1).is_invalid());
}

#[test]
fn classes() {
    // Operators run together whatever they are, separators don't.
    let buf = TokenBuffer::new("a<<=b+-*c::d[(", &CHAR_CLASS_TABLE);
    let expected = [
        ('A', "a"),
        ('<', "<<="),
        ('A', "b"),
        ('+', "+-*"),
        ('A', "c"),
        (':', ":"),
        (':', ":"),
        ('A', "d"),
        ('[', "["),
        ('(', "("),
    ];
    assert_eq!(list(&buf), expected);
    // A digit goes on with a word and letters with a number.
    assert_eq!(list(&TokenBuffer::new("a1b 1a2", &CHAR_CLASS_TABLE)), [('A', "a1b"), ('1', "1a2")]);
    // Control characters stand alone.
    let buf = TokenBuffer::new("a\u{1}\u{1}\u{7f}b", &CHAR_CLASS_TABLE);
    assert_eq!(texts(&buf), ["a", "\u{1}", "\u{1}", "\u{7f}", "b"]);
    assert_eq!(buf.get(3).type_(), TokenType(0x7F));
}

#[test]
fn whitespace() {
    // Before the first token it is an empty token.
    let buf = TokenBuffer::new(" \t a \t b  ", &CHAR_CLASS_TABLE);
    assert_eq!(list(&buf), [(' ', ""), ('A', "a"), ('A', "b")]);
    assert_eq!(buf.offsets[..4], [0, 3, 7, 10]);
    assert_eq!(buf.offsets_end[..4], [0, 4, 8, 10]);
    assert_eq!(buf.lengths[..3], [0, 1, 1]);
    // New lines are tokens, but not in BSL.
    let text = "\na \n\n b";
    let expected = [('\n', "\n"), ('A', "a"), ('\n', "\n"), ('\n', "\n"), ('A', "b")];
    assert_eq!(list(&TokenBuffer::new(text, &CHAR_CLASS_TABLE)), expected);
    let buf = TokenBuffer::new(text, &bsl_table());
    assert_eq!(list(&buf), [('\n', ""), ('A', "a"), ('A', "b")]);
    assert_eq!(buf.get(1).str_with_whitespace(), "a \n\n ");
    // A carriage return is a separator in both.
    assert_eq!(list(&TokenBuffer::new("a\r\nb", &bsl_table())), [('A', "a"), ('\r', "\r"), ('A', "b")]);

    assert_eq!(list(&TokenBuffer::new("  ", &CHAR_CLASS_TABLE)), [(' ', "")]);
    let mut empty = TokenBuffer::new("", &CHAR_CLASS_TABLE);
    empty.merge_complex_literals(true);
    assert_eq!(empty.size(), 0);
    assert!(empty.front().is_invalid());
}

#[test]
fn numbers() {
    for text in ["1", "1.0", "1.0e-5f", "1e+3", "0x1Fu", "10.", "1.f"] {
        assert_eq!(list(&bsl(text)), [('1', text)]);
        assert_eq!(list(&plain(text)), [('1', text)]);
        assert_eq!(list(&bsl(&format!("a {text} ;"))), [('A', "a"), ('1', text), (';', ";")]);
    }
    assert_eq!(texts(&bsl("1.0 - 2")), ["1.0", "-", "2"]);
    assert_eq!(texts(&bsl("1-2")), ["1", "-", "2"]);
    assert_eq!(texts(&bsl("1.0*2.0")), ["1.0", "*", "2.0"]);
    assert_eq!(texts(&bsl("1.0e- 5")), ["1.0e-", "5"]);
    // Only a small e makes an exponent.
    assert_eq!(texts(&bsl("1E+3")), ["1E", "+", "3"]);
    // Which one before the sign isn't asked: this subtraction is one number.
    assert_eq!(texts(&bsl("0x1e-5")), ["0x1e-5"]);
    // An operator that starts with the dot is part of the number, and so is what follows.
    assert_eq!(texts(&bsl("1.+b")), ["1.+b"]);
    // The dot doesn't start a number.
    assert_eq!(list(&bsl(".5f")), [('.', "."), ('1', "5f")]);
}

#[test]
fn strings() {
    for text in [r#""""#, r#""a b""#, r#""a\"b""#, r#""\\""#, r#""// /* 1.0""#, "\"a\nb\"", "\"\u{e9}\""] {
        assert_eq!(list(&bsl(&format!("x({text}) y"))), [('A', "x"), ('(', "("), ('"', text), (')', ")"), ('A', "y")]);
    }
    assert_eq!(list(&bsl(r#""a""b""#)), [('"', r#""a""#), ('"', r#""b""#)]);
    // Without an end it goes on to the end of the text.
    assert_eq!(list(&bsl("x \"a b ")), [('A', "x"), ('"', "\"a b ")]);
    // Not sure of the original: it reads memory it never wrote for the end of the token here, and past the end of
    // the arrays for the second one.
    assert_eq!(list(&bsl("x \"a b")), [('A', "x"), ('"', "\"a b")]);
    assert_eq!(list(&bsl("\"a\\")), [('"', "\"a\\")]);
}

#[test]
fn comments() {
    assert_eq!(list(&bsl("a // b \"c 1.0\nd")), [('A', "a"), ('Z', "// b \"c 1.0"), ('A', "d")]);
    assert_eq!(bsl("// b\n  d").get(0).str_with_whitespace(), "// b\n  ");
    // The new line is a token of its own here and becomes part of the comment.
    assert_eq!(list(&plain("a // b\nd")), [('A', "a"), ('Z', "// b\n"), ('A', "d")]);
    assert_eq!(list(&bsl("/* a\n * b */c")), [('Z', "/* a\n * b */"), ('A', "c")]);
    assert_eq!(list(&bsl("/**/ c")), [('Z', "/**/"), ('A', "c")]);
    assert_eq!(list(&bsl("// \u{e9}\nc")), [('Z', "// \u{e9}"), ('A', "c")]);
    // Without an end.
    assert_eq!(list(&bsl("a //")), [('A', "a"), ('Z', "//")]);
    assert_eq!(list(&bsl("/* a b")), [('Z', "/* a b")]);
    // Not comments.
    assert_eq!(list(&bsl("a / b /= c /")), [('A', "a"), ('/', "/"), ('A', "b"), ('/', "/="), ('A', "c"), ('/', "/")]);
    // Operators that touch: one before hides the comment, one behind goes with it.
    assert_eq!(list(&bsl("a*//b")), [('A', "a"), ('*', "*//"), ('A', "b")]);
    assert_eq!(list(&bsl("/*a*/+b")), [('Z', "/*a*/+"), ('A', "b")]);
}

#[test]
fn directives() {
    let expected = [('#', "#"), ('A', "define"), ('A', "A"), ('1', "1"), ('#', "#"), ('A', "endif")];
    assert_eq!(list(&bsl("#define A 1\n#endif")), expected);
    assert_eq!(list(&bsl("a##b")), [('A', "a"), ('#', "#"), ('#', "#"), ('A', "b")]);
}

#[test]
fn angle_brackets() {
    assert_eq!(texts(&bsl("vec<float, 3> a")), ["vec", "<", "float", ",", "3", ">", "a"]);
    assert_eq!(texts(&bsl("A<B<int>> c")), ["A", "<", "B", "<", "int", ">", ">", "c"]);
    for op in ["<", ">", "<<", ">>", "<=", ">=", "<<=", ">>="] {
        let text = format!("a {op} b");
        let buf = bsl(&text);
        assert_eq!(list(&buf), [('A', "a"), (op.as_bytes()[0] as char, op), ('A', "b")]);
    }
    // No space before: the first one is a template's.
    assert_eq!(texts(&bsl("a<<b")), ["a", "<", "<", "b"]);
    assert_eq!(texts(&bsl("a<<=b")), ["a", "<", "<=", "b"]);
    assert_eq!(texts(&bsl("ab>>=c")), ["ab", ">", ">", "=", "c"]);
    // The original's look back for the first `>` never reads the text's first character, so these join.
    assert_eq!(texts(&bsl("a>>=b")), ["a", ">", ">=", "b"]);
    assert_eq!(texts(&bsl("a >>> b")), ["a", ">>", ">", "b"]);
    assert_eq!(texts(&bsl("a > > b")), ["a", ">", ">", "b"]);
    assert_eq!(texts(&bsl("p->x")), ["p", "-", ">", "x"]);
    // The very first token is left alone.
    assert_eq!(texts(&bsl("<= a")), ["<", "=", "a"]);
    // Without the flag nothing is merged.
    let mut buf = TokenBuffer::new("a << b", &bsl_table());
    buf.merge_complex_literals(false);
    assert_eq!(texts(&buf), ["a", "<", "<", "b"]);
}

#[test]
fn long_identifiers() {
    for (size, length) in [(1, 1), (126, 126), (127, 127), (128, 127), (400, 127)] {
        let word = "a".repeat(size);
        let buf = TokenBuffer::new(&word, &CHAR_CLASS_TABLE);
        assert_eq!(list(&buf), [('A', word.as_str())]);
        assert_eq!(buf.lengths[0], length);
    }
}

#[test]
fn other_bytes() {
    // The class None: a token of each byte. Its text isn't a whole character.
    let buf = TokenBuffer::new("a\u{e9}b", &CHAR_CLASS_TABLE);
    assert_eq!(list(&buf), [('A', "a"), ('\u{c3}', ""), ('\u{a9}', ""), ('A', "b")]);
}

#[test]
fn views() {
    let mut buf = bsl("a (b c) d");
    assert_eq!(buf.substr(buf.get(1), buf.get(4), false), "(b c)");
    assert_eq!(buf.substr(buf.get(1), buf.get(4), true), "(b c) ");
    // An end before the start: the rest of the text.
    assert_eq!(buf.substr(buf.get(3), buf.get(0), false), "c) d");
    assert_eq!(buf.back().str(), "d");
    assert_eq!(buf.front().next(2).str(), "b");
    assert_eq!(buf.back().prev(1).str(), ")");
    assert!(buf.front().prev(1).is_invalid());
    // The next text of the same buffer, a shorter one.
    buf.process("x y", &CHAR_CLASS_TABLE);
    assert_eq!(list(&buf), [('A', "x"), ('A', "y")]);
    assert!(buf.get(2).is_invalid());
}

#[test]
fn atoms() {
    let mut map = IdentifierMap::new();
    assert_eq!(map.max_atom_value(), 0);
    // One slot of 8 bytes for the header, then the text.
    assert_eq!(map.lookup_or_add("_"), 0);
    assert_eq!(map.lookup_or_add("if"), 2);
    assert_eq!(map.lookup_or_add("namespace"), 4);
    assert_eq!(map.lookup_or_add("eight_ch"), 7);
    assert_eq!(map.lookup_or_add(&"b".repeat(33)), 9);
    assert_eq!(map.lookup_or_add("c"), 15);
    assert_eq!(map.max_atom_value(), 17);
    // Same length, first, middle and last character, so the same hash.
    assert_eq!(IdentifierMap::str_hash("axbxc"), IdentifierMap::str_hash("aybyc"));
    assert_eq!(map.lookup_or_add("axbxc"), 17);
    assert_eq!(map.lookup_or_add("aybyc"), 19);
    assert_eq!(map.lookup_or_add("azbzc"), 21);
    for (word, atom) in [("_", 0), ("if", 2), ("namespace", 4), ("axbxc", 17), ("aybyc", 19), ("azbzc", 21)] {
        assert_eq!(map.lookup_or_add(word), atom);
    }
    assert_eq!(IdentifierMap::str_hash("a"), 17769);
}

#[test]
fn keywords() {
    let mut map = IdentifierMap::new();
    map.lookup_or_add("_");
    let words = [map.make_keyword("if", TokenType::If), map.make_keyword("namespace", TokenType::Namespace)];
    assert_eq!((words[0].atom, words[1].atom), (2, 4));
    let table = KeywordTable::new(&words);
    assert_eq!(table.get(2), TokenType::If);
    assert_eq!(table.get(4), TokenType::Namespace);
    for atom in [0, 6, 7, 126, 128, 130, 132, 65535] {
        assert_eq!(table.get(atom), TokenType::Word);
    }
    let mut buf = bsl("if (x) namespace 1 if iff");
    buf.compute_lengths();
    buf.atomize_words(&mut map, &table);
    let types: Vec<_> = buf.tokens().map(|tok| tok.type_().0 as char).collect();
    assert_eq!(types, ['i', '(', 'A', ')', 'n', '1', 'i', 'A']);
    let atoms: Vec<_> = [0, 2, 4, 6, 7].iter().map(|i| buf.get(*i).atom()).collect();
    assert_eq!(atoms, [2, 7, 4, 2, 9]);
}

#[test]
fn order_of_atoms() {
    let table = KeywordTable::new(&[]);
    let atoms = |text: &str| {
        let mut map = IdentifierMap::new();
        let mut buf = TokenBuffer::new(text, &CHAR_CLASS_TABLE);
        buf.atomize_words(&mut map, &table);
        (buf.tokens().map(|tok| tok.atom()).collect::<Vec<_>>(), map.max_atom_value())
    };
    // Short words come first, whatever their place.
    assert_eq!(atoms("long_name_of_seventeen_chars ab nine_char cd ab"), (vec![7, 0, 4, 2, 0], 12));
    // In every 64 tokens anew.
    let (list, _) = atoms(&format!("nine_char {}b", "a ".repeat(63)));
    assert_eq!(list.len(), 65);
    assert_eq!((list[0], list[1], list[63], list[64]), (2, 0, 0, 5));
}

/// FNV-1a over the little endian bytes of numbers.
struct Fnv(u64);

impl Fnv {
    fn new() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }

    fn add(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
        }
    }
}

/// Everything the lexer makes of a text. `mode`: 0 only cut, 1 merged, 2 merged with the flag for angle brackets.
fn dump(hash: &mut Fnv, text: &str, table: &[CharClass; 128], mode: u32) {
    let mut buf = TokenBuffer::new(text, table);
    if mode != 0 {
        buf.merge_complex_literals(mode == 2);
        buf.compute_lengths();
    }
    let word: Vec<bool> = buf.tokens().map(|tok| tok == TokenType::Word).collect();
    let mut map = IdentifierMap::new();
    map.lookup_or_add("_");
    let words = [
        map.make_keyword("if", TokenType::If),
        map.make_keyword("for", TokenType::For),
        map.make_keyword("struct", TokenType::Struct),
        map.make_keyword("namespace", TokenType::Namespace),
        map.make_keyword("return", TokenType::Return),
        map.make_keyword("template", TokenType::Template),
        map.make_keyword("a_name_of_seventeen", TokenType::Class),
    ];
    buf.atomize_words(&mut map, &KeywordTable::new(&words));
    let size = buf.size() as usize;
    hash.add(buf.size());
    for (i, is_word) in word.iter().enumerate().take(size) {
        hash.add(buf.types[i].0.into());
        hash.add(buf.offsets[i]);
        hash.add(buf.offsets_end[i]);
        hash.add(buf.lengths[i].into());
        hash.add(if *is_word { buf.atoms[i].into() } else { 0 });
    }
    hash.add(buf.types[size].0.into());
    hash.add(buf.offsets[size]);
    hash.add(map.max_atom_value().into());
}

#[rustfmt::skip]
const FRAGMENTS: &[&str] = &[
    " ", " ", " ", " ", " ", "\n", "\n", "\t", "  ", "\r\n", "a", "b2", "if", "for", "struct", "namespace", "return", "template",
    "a_name_of_seventeen", "a_name_longer_than_twentyfour", "a_name_that_is_longer_than_thirty_two_characters",
    "eight_ch", "nine_char", "sixteen_chars_ab", "seventeen_chars_a", "0", "1", "23", "1.0", "1.0e-5f", "0x1Fu", "2e", "e", ".5", "f",
    ".", "+", "-", "*", "/", "=", "<", ">", "<<", ">>", "<=", ">=", "==", "<<=", ">>=", "->", "!", "&&", "||", "%", "^", "|", "&",
    "(", ")", "[", "]", "{", "}", ";", ",", ":", "::", "?", "~", "@", "$", "`", "#", "##", "#define ", "\"", "\"str\"", "\"e\\\"s\"",
    "\\", "'", "//", "// comment\n", "/* c */", "/*", "*/", "vec<float, 3>", "Vec<Vec<int>> ", "a < b", "a > b", "\u{1}", "\u{7f}",
];

/// 1000 texts put together from the fragments above, for each class table and mode. The hashes were printed by the
/// original's lexit.cc (v5.3.1), built with its SSE4.2 path, for the same texts.
#[test]
fn same_as_the_original() {
    let mut x: u64 = 1;
    let mut next = || {
        x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (x >> 33) as u32 as usize
    };
    let expected: [[u64; 3]; 2] = [
        [0x1762_c371_76ee_f836, 0xf582_cfd6_a14f_800d, 0x301e_88c5_dcab_d35b],
        [0xb083_84de_69f3_3953, 0x5f4b_13f2_31bc_1867, 0x57fa_dcb1_7e2e_cfdd],
    ];
    for (table, expected) in [CHAR_CLASS_TABLE, bsl_table()].iter().zip(expected) {
        for (mode, expected) in (0..).zip(expected) {
            let mut hash = Fnv::new();
            for _ in 0..1000 {
                let count = next() % 300;
                let mut text: String = (0..count).map(|_| FRAGMENTS[next() % FRAGMENTS.len()]).collect();
                text.push_str(" x ");
                dump(&mut hash, &text, table, mode);
            }
            assert_eq!(hash.0, expected, "mode {mode}: {:016x}", hash.0);
        }
    }
}
