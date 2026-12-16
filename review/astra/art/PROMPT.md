# Drawing the pictures for Team FinancialForce

Paste everything below the line, then attach the part you're working on.

---

You're drawing pictures and small diagrams for a web app made by a team of high school students for the Presidential AI Challenge. It helps other high school students (ages 14 to 18) plan toward goals: investing, education, managing money and finding a job. Students answer six questions, swipe through cards of pathways, and keep a plan. The app runs on phones and school Chromebooks.

The team's own mockup (`ref/team-mockup.png`) and logo (`ref/team-logo-mark.png`) set the look: soft, friendly, flat illustration in the logo's blues with a touch of gold, rounded shapes, a gentle sky, green hills. The app as it stands is in `ref/` too. Your pictures should make it feel like the mockup.

## How to draw

1. **Each picture is SVG code** that you write out in full. No raster images, no links to anything.
2. **Use only these elements**: `svg`, `g`, `path`, `circle`, `ellipse`, `rect`, `line`, `polyline`, `polygon`, `defs`, `linearGradient`, `radialGradient`, `stop`, `clipPath`. No `text`, `style`, `script`, `image`, `use`, `foreignObject`, `title` or `desc`, and no `style=` or `class=` attributes. Set colours with `fill`, `stroke` and `stop-color`.
3. **Use only the palette's colours**, written as the hex code in the part's table, or `none`, or `url(#an-id-in-the-same-drawing)` for a gradient. Opacity is fine.
4. **Use the exact viewBox** the part gives, `xmlns="http://www.w3.org/2000/svg"`, and keep under its byte limit. Round coordinates to whole numbers or one decimal place.
5. **No words, letters, digits or symbols** in any picture: no labels, no dollar signs, no numbers on things. Signs, papers and screens stay blank. The page puts the words beside the picture.
6. **One style across every part**: flat shapes, outlined in `#0b1f4d` at a stroke width of 3 (2 on the 160 by 160 badges and panels), round joins and caps, soft gradients at most. A transparent background unless the part says otherwise. The page shows each picture on a light tile, `#e8f0fd`, in both light and dark mode.
7. **People are simple and friendly**: round heads, a dot or short line for eyes, no detailed faces, mixed skin tones from the palette, teenagers or young adults. No one who looks like a real person.

## What the pictures mustn't say

The app gives general, sourced advice. It never picks an investment and never promises a money result. So:

- Nothing suggests money grows by itself or that a choice pays off: no arrows going up over money, no growing piles of coins, no charts with values.
- No bank, credit union, company, college or brand: no logos, crests, flags or recognisable buildings.
- Nothing frightening or shaming about debt or money.
- In the diagrams (part 4), each panel shows only what the step's own text says. The caption under each panel uses only words from that text.

## How to reply

Reply with a Markdown file named like the part you were given (for example `part-1-welcome.md`). For each id in the part, write the id in square brackets on its own line, then the SVG in a fenced block:

    [welcome-signpost]
    ```svg
    <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 360">
      ...
    </svg>
    ```

For a diagram panel, add its caption on the line after the block:

    [dia-apprentice.1]
    ```svg
    <svg ...>...</svg>
    ```
    [dia-apprentice.1 caption] Training on the job

At the end you can add a section headed "Questions to resolve". Only the id lines, the SVG blocks and the caption lines are read; everything else is left alone.
