import type { Theme } from "@fluentui/react-components";

import type { AccentPalette } from "../lib/tauri";
import { mix, parseHex, toHex, type Rgb } from "./accentTheme";

/** WCAG minimums: a control or icon against what is behind it, and text. */
export const ICON_CONTRAST = 3;
export const TEXT_CONTRAST = 4.5;

const WHITE = "#ffffff";
const BLACK = "#000000";

const HOVER_STEP = 0.1;
const PRESSED_STEP = 0.2;

function luminance({ r, g, b }: Rgb): number {
  const linear = (channel: number) => {
    const c = channel / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
}

/** WCAG contrast ratio, from 1 to 21. An unreadable colour counts as 1. */
export function contrast(a: string, b: string): number {
  const [x, y] = [parseHex(a), parseHex(b)];
  if (!x || !y) return 1;
  const [dark, light] = [luminance(x), luminance(y)].sort((m, n) => m - n);
  return (light + 0.05) / (dark + 0.05);
}

/**
 * The first candidate that reaches `minimum` over every background, or the one
 * that gets closest when none does.
 */
export function pickReadable(
  candidates: readonly [string, ...string[]],
  backgrounds: readonly string[],
  minimum: number,
): string {
  const worst = (color: string) =>
    Math.min(...backgrounds.map((background) => contrast(color, background)));
  return (
    candidates.find((color) => worst(color) >= minimum) ??
    candidates.reduce((best, color) => (worst(color) > worst(best) ? color : best))
  );
}

/** Moves a state away from the surface, so that it never loses contrast. */
function step(color: string, isDark: boolean, amount: number): string {
  const [away, back] = isDark ? [WHITE, BLACK] : [BLACK, WHITE];
  // Already at the end of the scale: moving back is the only visible change.
  const target = contrast(color, away) < 1.1 ? back : away;
  const [from, to] = [parseHex(color), parseHex(target)];
  return from && to ? toHex(mix(from, to, amount)) : color;
}

type Surfaces = Pick<Theme, "colorNeutralBackground1" | "colorBrandBackground2">;

/**
 * The accent tokens mapped the way WinUI does: Light 2 and Light 3 on dark,
 * Dark 1 and Dark 2 on light, moving on when a shade is not readable.
 *
 * @see docs/visual-windows-11.md
 */
export function readableAccent(
  palette: AccentPalette,
  isDark: boolean,
  theme: Surfaces,
): Partial<Theme> {
  // The active device row paints its mark over the brand tint.
  const backgrounds = [theme.colorNeutralBackground1, theme.colorBrandBackground2];

  const fills: [string, ...string[]] = isDark
    ? [palette.light2, palette.light3, WHITE]
    : [palette.dark1, palette.dark2, palette.dark3, BLACK];
  const fill = pickReadable(fills, backgrounds, ICON_CONTRAST);
  // A button carries text, so what limits its fill is that text.
  const onButton = isDark ? BLACK : WHITE;
  const button = pickReadable(fills, [onButton], TEXT_CONTRAST);
  const text = pickReadable(
    isDark
      ? [palette.light3, WHITE]
      : [palette.dark2, palette.dark3, BLACK],
    backgrounds,
    TEXT_CONTRAST,
  );

  const fillHover = step(fill, isDark, HOVER_STEP);
  const fillPressed = step(fill, isDark, PRESSED_STEP);
  const textHover = step(text, isDark, HOVER_STEP);
  const textPressed = step(text, isDark, PRESSED_STEP);

  return {
    colorBrandBackground: button,
    colorBrandBackgroundHover: step(button, isDark, HOVER_STEP),
    colorBrandBackgroundPressed: step(button, isDark, PRESSED_STEP),
    colorBrandBackgroundSelected: button,
    colorNeutralForegroundOnBrand: onButton,
    colorCompoundBrandBackground: fill,
    colorCompoundBrandBackgroundHover: fillHover,
    colorCompoundBrandBackgroundPressed: fillPressed,
    colorCompoundBrandStroke: fill,
    colorCompoundBrandStrokeHover: fillHover,
    colorCompoundBrandStrokePressed: fillPressed,
    colorNeutralStrokeAccessibleSelected: fill,
    colorBrandStroke1: fill,
    colorBrandForeground1: text,
    colorBrandForeground2: text,
    colorBrandForegroundLink: text,
    colorBrandForegroundLinkHover: textHover,
    colorBrandForegroundLinkPressed: textPressed,
    colorBrandForegroundLinkSelected: text,
    colorCompoundBrandForeground1: text,
    colorCompoundBrandForeground1Hover: textHover,
    colorCompoundBrandForeground1Pressed: textPressed,
    colorNeutralForeground2BrandHover: text,
    colorNeutralForeground2BrandPressed: textPressed,
    colorNeutralForeground2BrandSelected: text,
    colorNeutralForeground3BrandHover: text,
    colorNeutralForeground3BrandPressed: textPressed,
    colorNeutralForeground3BrandSelected: text,
  };
}
