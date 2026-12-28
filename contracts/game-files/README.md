# Converted game files

The game server reads one folder of converted game files at startup
([AD-12](../../docs/initiative-palaestra-v1/arch-spine-palaestra-v1/arch-spine-palaestra-v1.md#ad-12--the-server-reads-converted-game-files)).
This folder describes its format. It holds no game file. The examples are
made up, apart from a few of the game's names, such as `mp_dm_spawn`.

The `gamefiles` crate reads this format. The compiled scripts and the map's
collision are not described yet.

## Folder

```text
maps/
  <map>/
    map.ents
```

`<map>` is the name of a map, made of `a-z`, `0-9` and `_` only. The server
refuses any other name.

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
