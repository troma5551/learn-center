-- learn-Center configuration (Lua).
-- A value set here wins over the Settings page. Remove "--" to use a line.
-- Save, then reload the page.

general {
  -- language = "en",      -- en, ar, fr, es
  -- style    = "minimal", -- minimal, library, wiki, notebook, magazine, terminal, focus
  -- layout   = "list",    -- grid, list
}

colors {
  -- color  = "black",     -- auto, light, dark, black, sepia, ocean, forest
  -- accent = "#7aa2f7",
  -- custom = true,        -- use ink and paper below
  -- ink    = "#c0caf5",
  -- paper  = "#1a1b26",
}

fonts {
  -- textFont = "inter",   -- system, inter, lora, merriweather, cairo ...
  -- codeFont = "fira-code",
}

text {
  -- size = 19, spacing = 1.9, width = 44, gap = 1,
  -- word = 0.05, letter = 0.01, weight = "400",
}

-- The lesson page is empty by default. Turn things on if you want them.
ui {
  -- header = true, toc = true, pager = true, progress = true,
  -- copy = true, favorite = true, notes = true,
}

-- Keyboard: next, prev, back, edit, menu
bind("ArrowRight", "next")
bind("ArrowLeft", "prev")
bind("Escape", "back")

-- Any CSS you like.
css [[
  /* article h1 { text-align: center; } */
]]
