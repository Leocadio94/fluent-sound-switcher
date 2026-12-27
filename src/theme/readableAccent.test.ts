import { describe, expect, it } from "vitest";

import type { AccentPalette } from "../lib/tauri";
import { paletteToBrand } from "./accentTheme";
import {
  contrast,
  ICON_CONTRAST,
  pickReadable,
  readableAccent,
  TEXT_CONTRAST,
} from "./readableAccent";

const PALETTES: Record<string, AccentPalette> = {
  // As Windows reported it on a machine with a muted accent.
  muted: {
    dark3: "#0f1224",
    dark2: "#292f40",
    dark1: "#454e5e",
    accent: "#515c6b",
    light1: "#657486",
    light2: "#a0aeb7",
    light3: "#d7e2e4",
  },
  // The Windows 11 default.
  blue: {
    dark3: "#001a68",
    dark2: "#003e92",
    dark1: "#0067c0",
    accent: "#0078d4",
    light1: "#0091f8",
    light2: "#4cc2ff",
    light3: "#99ebff",
  },
  // Synthetic extremes: the usual shade is the wrong one for one of the themes.
  yellow: {
    dark3: "#6b4a00",
    dark2: "#9e6f00",
    dark1: "#d99a00",
    accent: "#ffb900",
    light1: "#ffc83d",
    light2: "#ffd970",
    light3: "#ffeba8",
  },
  nearBlack: {
    dark3: "#000000",
    dark2: "#050505",
    dark1: "#0a0a0a",
    accent: "#101010",
    light1: "#1c1c1c",
    light2: "#2e2e2e",
    light3: "#484848",
  },
};

/** The two surfaces, as Fluent derives them for a given palette. */
function surfaces(palette: AccentPalette, isDark: boolean) {
  const brand = paletteToBrand(palette)!;
  return {
    colorNeutralBackground1: isDark ? "#292929" : "#ffffff",
    colorBrandBackground2: isDark ? brand[20] : brand[160],
  };
}

const accentFor = (palette: AccentPalette, isDark: boolean) =>
  readableAccent(palette, isDark, surfaces(palette, isDark));

describe("contrast", () => {
  it("matches the WCAG reference points", () => {
    expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 5);
    expect(contrast("#ffffff", "#ffffff")).toBe(1);
    expect(contrast("#767676", "#ffffff")).toBeCloseTo(4.54, 2);
  });

  it("treats an unreadable colour as no contrast", () => {
    expect(contrast("nope", "#ffffff")).toBe(1);
  });
});

describe("pickReadable", () => {
  it("keeps the first candidate that is enough, not the strongest", () => {
    expect(pickReadable(["#767676", "#000000"], ["#ffffff"], 4.5)).toBe("#767676");
  });

  it("has to be readable over every background", () => {
    expect(
      pickReadable(["#ffffff", "#ffff00"], ["#000000", "#ffffff"], 1.05),
    ).toBe("#ffff00");
  });

  it("falls back to the closest one when none is enough", () => {
    expect(pickReadable(["#eeeeee", "#999999"], ["#ffffff"], 4.5)).toBe("#999999");
  });
});

describe("readableAccent", () => {
  it("uses the shades WinUI uses when they are readable", () => {
    const { blue } = PALETTES;
    const dark = accentFor(blue, true);
    expect(dark.colorCompoundBrandBackground).toBe(blue.light2);
    expect(dark.colorBrandForeground1).toBe(blue.light3);
    const light = accentFor(blue, false);
    expect(light.colorCompoundBrandBackground).toBe(blue.dark1);
    expect(light.colorBrandForeground1).toBe(blue.dark2);
  });

  it("moves to another shade when the usual one is too weak", () => {
    const { yellow } = PALETTES;
    expect(accentFor(yellow, false).colorBrandBackground).not.toBe(yellow.dark1);
  });

  for (const [name, palette] of Object.entries(PALETTES)) {
    for (const isDark of [true, false]) {
      it(`is readable with the ${name} accent on ${isDark ? "dark" : "light"}`, () => {
        const accent = accentFor(palette, isDark);
        for (const background of Object.values(surfaces(palette, isDark))) {
          expect(
            contrast(accent.colorCompoundBrandBackground!, background),
          ).toBeGreaterThanOrEqual(ICON_CONTRAST);
          expect(
            contrast(accent.colorBrandForeground1!, background),
          ).toBeGreaterThanOrEqual(TEXT_CONTRAST);
        }
        // The empty part of the volume bars, `colorNeutralStroke1`.
        expect(
          contrast(
            accent.colorCompoundBrandBackground!,
            isDark ? "#666666" : "#d1d1d1",
          ),
        ).toBeGreaterThanOrEqual(2.5);
        expect(
          new Set([
            accent.colorBrandBackground,
            accent.colorBrandBackgroundHover,
            accent.colorBrandBackgroundPressed,
          ]).size,
        ).toBe(3);
        for (const fill of [
          accent.colorBrandBackground!,
          accent.colorBrandBackgroundHover!,
          accent.colorBrandBackgroundPressed!,
        ]) {
          expect(
            contrast(accent.colorNeutralForegroundOnBrand!, fill),
          ).toBeGreaterThanOrEqual(TEXT_CONTRAST);
        }
      });
    }
  }
});
