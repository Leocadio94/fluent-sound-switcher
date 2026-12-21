import { useState } from "react";

import { useHotkeyHints } from "../hooks/useHotkeyHints";
import { useTauriEvent } from "../hooks/useTauriEvent";
import type { FlyoutView } from "../lib/tauri";
import { useLeaving, useWindowMotion } from "../theme/motion";
import Flyout from "./Flyout";
import TrayMenu from "./TrayMenu";

/**
 * The flyout window serves two faces: the device quick-switch list and the
 * tray's right-click menu. The backend says which one on every open.
 */
export default function FlyoutHost() {
  const [view, setView] = useState<FlyoutView>({
    kind: "devices",
    opened: 0,
    width: 300,
    flush: false,
  });
  const { opened, width, flush } = view;

  useTauriEvent<FlyoutView>("flyout-view", ({ payload }) => setView(payload));

  // Read here and not by each face: the menu remounts on every open and would
  // show its first frame without the user's shortcut.
  const hotkeys = useHotkeyHints();
  const isMenu = view.kind === "menu";

  const leaving = useLeaving("flyout-leave", "flyout-view");
  const motion = useWindowMotion(flush ? "none" : "rise", leaving);

  return (
    // Not the viewport's width: while hidden, that is still the other face's.
    <div className={motion} style={{ width }}>
      {view.kind === "menu" && (
        // Keyed by the open, so each one starts with no stale focus.
        <TrayMenu
          key={opened}
          items={view.items}
          flush={flush}
          opened={opened}
          hotkeys={hotkeys}
        />
      )}
      {/* Kept mounted behind the menu: remounting would reload the devices and
          open at the height of a spinner. */}
      <div hidden={isMenu}>
        <Flyout flush={flush} opened={isMenu ? null : opened} hotkeys={hotkeys} />
      </div>
    </div>
  );
}
