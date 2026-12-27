import { tokens } from "@fluentui/react-components";

/**
 * How much of the theme's surface colour is laid over the Acrylic, in percent.
 * The light theme needs more: a dark window behind turns thinner glass grey.
 * @see docs/janela-material.md
 */
export const ACRYLIC_TINT_PERCENT = { light: 85, dark: 60 };

/** Follows the `color-scheme` that the app pins to its resolved theme. */
function perTheme(light: string, dark: string): string {
  return `light-dark(${light}, ${dark})`;
}

function translucent(color: string, percent: number): string {
  return `color-mix(in srgb, ${color} ${percent}%, transparent)`;
}

/** `surface` (a Fluent colour token) made translucent, for painting over Acrylic. */
export function acrylicTint(surface: string): string {
  return perTheme(
    translucent(surface, ACRYLIC_TINT_PERCENT.light),
    translucent(surface, ACRYLIC_TINT_PERCENT.dark),
  );
}

// Fluent's light fills are opaque near-whites, which glare over grey glass. These
// darken whatever is behind instead, like WinUI's; dark keeps Fluent's own.

/** Hover fill that reads the same over glass and over a solid card. */
export const subtleHover = perTheme(
  translucent("black", 5),
  tokens.colorSubtleBackgroundHover,
);

/** Pressed counterpart of {@link subtleHover}. */
export const subtlePressed = perTheme(
  translucent("black", 8),
  tokens.colorSubtleBackgroundPressed,
);

/** Dividers and outlines. Over white, the same grey as Fluent's. */
export const subtleStroke = perTheme(
  translucent("black", 12),
  tokens.colorNeutralStroke2,
);

/** The empty part of a volume bar. Fluent's own nearly matches the accent fill. */
export const railFill = perTheme(
  translucent("black", 18),
  tokens.colorNeutralStroke1,
);

/** Fill of the device in use, over glass or a solid card. */
export const selectedFill = perTheme(
  translucent(tokens.colorCompoundBrandBackground, 10),
  tokens.colorBrandBackground2,
);
