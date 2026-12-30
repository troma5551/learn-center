# How to write lessons

## In the app

Open a subject, tap **Add lesson**, write, tap **Preview**, then **Save**. To change a lesson, open it and tap **Edit**. You can also **Import files** (`.md`).

## The first line

Start with `# Your title`. Use `##` and `###` for sections; two or more create a table of contents.

## Text

```markdown
**bold**  *italic*  `code`
- list item
1. numbered item
| Name | Value |
|---|---|
| a | 1 |
```

## Code

````markdown
```c
int x = 5;
```
````

## Math and chemistry

```markdown
Inline: $v = v_0 + at$
Block: $$F = ma$$
Reaction: $$\ce{H2 + Cl2 -> 2HCl}$$
```

## Highlight boxes

```markdown
> [!LAW]
> Your law here
```

Types: `LAW`, `NOTE`, `IMPORTANT`, `EXAMPLE`, `WARNING`.

## Images

Tap **Image** in the editor. The file is stored in the subject's `images` folder.
