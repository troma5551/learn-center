# How to write lessons

## Three steps

1. Open a subject and tap **Add lesson** (to change one, open it, tap `⋯`, then **Edit**).
2. Write. The preview below updates by itself.
3. Tap **Save**.

The buttons above the editor insert ready examples, so you don't have to memorize anything.

## Basics

```markdown
# Lesson title
## Section
**bold**  *italic*  `code`
- list item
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
Reaction: $$\ce{2H2 + O2 -> 2H2O}$$
```

## Boxes

```markdown
> [!LAW]
> Your law here
```

Types: `LAW`, `NOTE`, `IMPORTANT`, `EXAMPLE`, `WARNING`.

## Drawings (SVG, an XML format)

Tap **SVG**, or write:

````markdown
```svg
<svg viewBox="0 0 200 100">
  <title>A triangle</title>
  <polygon points="100,10 180,90 20,90" fill="#4f8cff"/>
</svg>
```
````

It looks like this:

```svg
<svg viewBox="0 0 200 100">
  <title>A triangle</title>
  <polygon points="100,10 180,90 20,90" fill="#4f8cff"/>
</svg>
```

To add a picture file (`.png`, `.jpg`, `.svg`), tap **Image**.

## Customize

Open **Lua** to change the look, or **Settings** for simple switches.

## Challenge

Create a subject and write one lesson that has a title, a `LAW` box and a drawing.
