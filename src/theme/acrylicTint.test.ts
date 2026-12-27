import { describe, expect, it } from "vitest";

import { ACRYLIC_TINT_PERCENT, acrylicTint } from "./acrylicTint";

describe("acrylicTint", () => {
  it("lets the blur through in both themes, each with its own strength", () => {
    const { light, dark } = ACRYLIC_TINT_PERCENT;
    expect(acrylicTint("var(--surface)")).toBe(
      `light-dark(color-mix(in srgb, var(--surface) ${light}%, transparent), ` +
        `color-mix(in srgb, var(--surface) ${dark}%, transparent))`,
    );
  });

  it("covers more in light, where a dark window behind would show as grey", () => {
    const { light, dark } = ACRYLIC_TINT_PERCENT;
    expect(light).toBeGreaterThan(dark);
    expect(light).toBeLessThan(100);
    expect(dark).toBeGreaterThan(0);
  });
});
