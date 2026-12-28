# Converted game files

The game server reads one folder of converted game files at startup
([AD-12](../../docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md#ad-12--the-server-reads-converted-game-files)).
This folder describes its format. It holds no game file. The examples are
made up, apart from a few of the game's names, such as `mp_dm_spawn`.

The `gamefiles` crate reads this format. The map's collision and the
instructions of the compiled scripts are not described yet.

## Folder

```text
maps/
  <map>/
    map.ents
scripts/
  <script name>
```

`<map>` is the name of a map, made of `a-z`, `0-9` and `_` only.

`<script name>` is the path of a script, such as
`maps/mp/gametypes/dm.gsc`: parts made of `a-z`, `0-9` and `_`, joined by
`/`, then `.gsc`. A name appears once: where the game holds two scripts of
one name, the converter keeps one. Client scripts (`.csc`) are not needed.

The server refuses any other map name or script name.

## Object list (`map.ents`)

The list of the objects placed in a map, spawn points included.

```text
{
"classname" "worldspawn"
}
{
"classname" "mp_dm_spawn"
"origin" "16 128 -48"
"angles" "0 90 0"
}
{
"classname" "invented_object"
"Label!#2" ""
}
```

### What the server requires

A file that breaks one of these rules is refused as a whole.

- UTF-8 text with LF line ends. The file ends with the last `}`, with or
  without one LF after it.
- A sequence of objects, with at least one. A line holding only `{` opens an
  object, a line holding only `}` closes it. Objects are never nested, and
  there is nothing between them.
- Inside an object, each line is `"key" "value"`, with exactly one space
  between the two. Neither holds a quote. A value may be empty.
- No key appears twice in one object.

The format has neither an object count nor an end mark: a file cut exactly
after an object looks complete, and the server cannot detect it.

### What the game's files look like

True of the multiplayer maps; other files may differ. The server does not
require these points.

- ASCII text with no CR, NUL or backslash. The longest line has 73 bytes.
- No LF after the last `}`.
- Map names use `a-z`, `0-9` and `_` only.
- Every object has a `classname`. The first object has `classname`
  `worldspawn`.
- A value can be empty.
- `origin` and `angles`, where present, are numbers separated by spaces.
- Free-for-all spawn points have `classname` `mp_dm_spawn`.

## Compiled scripts

Integers are little-endian. An offset counts from the start of the file.

### Header, 64 bytes

| Offset | Size | Content |
|---|---|---|
| 0 | 8 | `80 47 53 43 0d 0a 00 06` |
| 8 | 4 | Unknown, differs between files |
| 12 | 4 | Offset of the include table |
| 16 | 4 | Offset of the animation tables |
| 20 | 4 | Offset of the code |
| 24 | 4 | Offset of the text reference table |
| 28 | 4 | Offset of the function table |
| 32 | 4 | Offset of the import table |
| 36 | 4 | Size of the file |
| 40 | 4 | Size of the file, again |
| 44 | 4 | Size of the code |
| 48 | 2 | Offset of the script's own name |
| 50 | 2 | Number of text references |
| 52 | 2 | Number of functions |
| 54 | 2 | Number of imports |
| 56 | 4 | Zero |
| 60 | 1 | Number of includes |
| 61 | 1 | Number of animation tables |
| 62 | 2 | Zero |

From offset 64 come texts, each ended by a zero byte. The first one is the
script's own name, with its extension.

### Tables

A script name in a table has no extension: `maps/mp/name` stands for the
file `scripts/maps/mp/name.gsc`.

**Include**, 4 bytes: a script whose functions this one uses.

| Size | Content |
|---|---|
| 4 | Offset of the script name |

**Function**, 12 bytes: a function that this script defines.

| Size | Content |
|---|---|
| 4 | Unknown |
| 4 | Offset of its first instruction |
| 2 | Offset of its name |
| 1 | Number of parameters |
| 1 | Flags, zero |

**Import**, 8 bytes, then 4 bytes per place: a function that this script
calls.

| Size | Content |
|---|---|
| 2 | Offset of the function name |
| 2 | Offset of the name of the script that has it, which may be an empty text; what an empty one means is not described |
| 2 | Number of places |
| 1 | Not described |
| 1 | Flags, meaning unknown |
| 4 each | Offset of a place in the code that uses it |

**Text reference**, 4 bytes, then 4 bytes per place: a text that the code
uses.

| Size | Content |
|---|---|
| 2 | Offset of the text |
| 1 | Number of places |
| 1 | Type, meaning unknown |
| 4 each | Offset of a place in the code that uses it |

The layout of an animation table is not described, and the server does not
read it.

### What the server requires

A file that breaks one of these rules is refused.

- The first 8 bytes are those of the header above.
- Both sizes in the header are the size of the file, so that a cut file is
  always detected.
- The code, and every table and text that the server reads, lie inside the
  file.
- The first instruction of a function and every place lie inside the code.
- The names and texts that the server reads are, added up, no longer than the
  file.
- A function name is UTF-8 text. A script name in a table is made of parts of
  `a-z`, `0-9` and `_`, joined by `/`. The name in an import may also be
  empty.

A text used by the code is bytes: it may hold control characters.

### What the game's files look like

True of the scripts shared by the multiplayer modes and of Nuketown's;
others may differ. The server does not require these points.

- The script's own name is at offset 64 and equals its path.
- The function table follows the code: its offset is the offset of the code
  plus its size.
- The import table and the text reference table end exactly where the next
  table or the file ends.
- The first instruction of a function is at a multiple of 4. The functions of
  a file are sorted by it.
- A function has 0 to 26 parameters.
- The flags of an import are 1 to 5, alone or with `0x10` added.
- The type of a text reference is 0 or 1.
- Script names and function names use `a-z`, `0-9` and `_` only, plus `/` in
  script names.
